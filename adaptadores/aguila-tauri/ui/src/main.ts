// Arranque de Águila: conecta el almacén, los comandos IPC, el mapa y los paneles.
import '@fontsource/archivo/500.css';
import '@fontsource/archivo/800.css';
import '@fontsource/ibm-plex-sans/400.css';
import '@fontsource/ibm-plex-sans/600.css';
import '@fontsource/jetbrains-mono/400.css';
import '@fontsource/jetbrains-mono/500.css';
import './estilos/app.css';
import { isTauri } from '@tauri-apps/api/core';
import { Almacen } from './estado/almacen';
import { descargarRegistro } from './estado/exportar';
import { NecesitaInstantanea, SincronizacionViva, type MarcaDeLectura } from './estado/sincronizacion';
import { comandos, escucharActualizacion, escucharError } from './ipc/comandos';
import type { ActualizacionViva, Doctrina, EstadoDeSesion, FichaDeEscenario } from './ipc/dto';
import { MapaDeAguila } from './mapa/capas';
import { conectarControles, type Vista } from './controles';
import { pintarAlertas, pintarResumenDeAlertas } from './paneles/alertas';
import { conectarPlan } from './paneles/decisiones';
import { pintarClinicas, pintarIncidentes, pintarUnidades } from './paneles/consola';
import { opcionesDeEscenario, pintarEscenarios } from './paneles/escenarios';
import { $, mmss } from './paneles/formato';
import { abrirFormulario, pintarPlan } from './paneles/plan';
import { pintarRegistro } from './paneles/registro';

const almacen = new Almacen();
const sincronizacion = new SincronizacionViva(almacen);
const vista: Vista = {
  fichas: [] as FichaDeEscenario[],
  doctrina: null as Doctrina | null,
  seleccion: null,
  filtro: { familia: 'todos', verUnidadEn: false, verJson: false },
  mapa: null,
};

export function avisarError(e: unknown): void {
  const el = $('#error');
  el.textContent = String(e instanceof Error ? e.message : e);
  el.hidden = false;
  setTimeout(() => { el.hidden = true; }, 6000);
}

function pintar(): void {
  const s = almacen.estado;
  const { reloj, resumen } = almacen;
  const doctrina = vista.doctrina;
  $('#reloj').textContent = mmss(reloj.t);
  const play = $('#bplay');
  play.textContent = reloj.corriendo ? '❚❚ Pausa' : reloj.terminado ? '✓ Terminado' : `▶ ${reloj.t > 0 ? 'Continuar' : 'Iniciar'}`;
  play.setAttribute('aria-pressed', String(reloj.corriendo));
  document.querySelectorAll<HTMLButtonElement>('#vel [data-vel]').forEach((b) => b.setAttribute('aria-pressed', String(Number(b.dataset.vel) === reloj.velocidad)));
  pintarIncidentes($('#incidentes'), s, reloj.t, doctrina);
  pintarPlan($('#plan'), s, reloj.t, doctrina, almacen.viva, almacen.fallada);
  pintarAlertas($('#alertas'), s);
  pintarResumenDeAlertas($('#resumen-alertas'), s);
  pintarUnidades($('#unidades'), s, resumen, vista.seleccion);
  pintarClinicas($('#clinicas'), s, resumen);
  pintarRegistro($('#log'), almacen.mensajes, vista.filtro);
  $('#cuenta').textContent = `${almacen.mensajes.length} mensajes · ${almacen.fallada ? 'sesión fallada: reiniciar' : almacen.sesionId ? 'ejecutor vivo' : 'sólo lectura'} · revisión ${almacen.revision}`;
  $<HTMLSelectElement>('#escenario').disabled = almacen.transicion;
  $<HTMLButtonElement>('#descargar-registro').disabled = !almacen.sesionId || almacen.transicion;
  document.querySelectorAll<HTMLButtonElement>('[data-act=play],[data-act=paso],[data-act=reiniciar],[data-vel]').forEach((b) => { b.disabled = b.dataset.act === 'reiniciar' ? !almacen.puedeReiniciar : !almacen.viva; });
  document.querySelectorAll<HTMLButtonElement>('[data-cargar]').forEach((b) => { b.disabled = almacen.transicion; });
  vista.mapa?.actualizar(s, reloj, vista.seleccion);
}

function instalar(estado: EstadoDeSesion, marca?: MarcaDeLectura): void {
  const anterior = almacen.sesionId;
  sincronizacion.instalar(estado, marca);
  const resumen = almacen.resumen!;
  if (resumen.sesion_id !== anterior) abrirFormulario(null);
  vista.mapa?.nuevaSesion(resumen).catch(avisarError);
  opcionesDeEscenario($<HTMLSelectElement>('#escenario'), vista.fichas, resumen.nombre);
  pintarEscenarios($('#escenarios'), vista.fichas, resumen.nombre);
  $('#anuncio').textContent = `Escenario ${resumen.nombre} cargado en modo ${resumen.modo ?? 'sólo lectura'}.`;
}

let recuperando = false;
async function recuperar(): Promise<void> {
  if (recuperando || almacen.transicion) return;
  recuperando = true;
  const id = almacen.sesionId;
  sincronizacion.comenzar();
  try {
    // Sólo relecturas acotadas. Un desborde no puede vender un snapshot incompleto como actual.
    for (let intento = 0; intento < 2; intento++) {
      const marca = sincronizacion.marcaLectura();
      const estado = await comandos.sesionActual();
      if (almacen.transicion || almacen.sesionId !== id) return;
      if (!estado) throw new Error('El ejecutor ya no tiene una sesión; cargue un escenario.');
      try { instalar(estado, marca); return; }
      catch (e) { if (!(e instanceof NecesitaInstantanea) || intento === 1) throw e; }
    }
  } catch (e) { almacen.marcarError(); avisarError(e); }
  finally { recuperando = false; }
}

function avisarFallo(error: unknown): void {
  almacen.marcarError();
  avisarError(error);
  void recuperar(); // Sólo consulta estado: no reenvía la decisión que pudo haberse aplicado.
}

function aplicar(a: ActualizacionViva): void {
  try { sincronizacion.recibir(a); }
  catch (e) { void recuperar(); throw e; }
}

async function cambiarSesion(llamada: () => Promise<EstadoDeSesion>): Promise<void> {
  if (almacen.transicion) throw new Error('Hay un cambio de sesión en curso.');
  almacen.fijarTransicion(true);
  sincronizacion.comenzar();
  let fallo = false;
  const marca = sincronizacion.marcaLectura();
  try { instalar(await llamada(), marca); }
  catch (e) { fallo = true; almacen.marcarError(); throw e; }
  finally { almacen.fijarTransicion(false); if (fallo) void recuperar(); }
}

export async function cargar(nombre: string): Promise<void> {
  await cambiarSesion(() => comandos.cargarEscenario(nombre));
}

async function reiniciar(): Promise<void> {
  const id = almacen.exigirSesionParaReinicio();
  await cambiarSesion(() => comandos.reiniciar(id));
}

async function restaurarInicial(): Promise<boolean> {
  for (let intento = 0; intento < 2; intento++) {
    const marca = sincronizacion.marcaLectura();
    const previa = await comandos.sesionActual();
    if (!previa) return false;
    try { instalar(previa, marca); return true; }
    catch (e) { if (!(e instanceof NecesitaInstantanea) || intento === 1) throw e; }
  }
  return false;
}

async function arrancar(): Promise<void> {
  if (!isTauri()) {
    avisarError('Águila necesita el shell de Tauri: ejecuta `npm run tauri dev` desde adaptadores/aguila-tauri/ui.');
    return;
  }
  // El mapa carga aparte: si WebGL falla, los paneles y el registro siguen funcionando.
  try {
    vista.mapa = new MapaDeAguila($('#mapa'), (id) => { vista.seleccion = vista.seleccion === id ? null : id; pintar(); }, avisarError);
  } catch (e) {
    avisarError(`El mapa no pudo iniciar (¿WebGL disponible?): ${e instanceof Error ? e.message : e}`);
  }
  almacen.suscribir(pintar);
  conectarControles({ almacen, vista, pintar, cargar, reiniciar, aplicar, descargar: () => descargarRegistro(almacen), avisarError: avisarFallo });
  conectarPlan($('#plan'), { pintar, avisar: avisarFallo, sesionId: () => almacen.exigirSesionViva(), aplicar });
  await escucharActualizacion((a) => { try { aplicar(a); } catch (e) { avisarFallo(e); } });
  await escucharError((e) => { if (sincronizacion.notificarError(e.sesion_id)) avisarFallo(e.error); });
  const [fichas, doctrina, capas] = await Promise.all([comandos.listarEscenarios(), comandos.obtenerDoctrina(), comandos.obtenerMapa()]);
  Object.assign(vista, { fichas, doctrina });
  $('#doct').textContent = `requiere_aprobacion: ${doctrina.reglas.requiere_aprobacion}`;
  vista.mapa?.cargarFondo(capas).catch(avisarError);
  if (!(await restaurarInicial())) {
    await cargar(fichas.find((f) => f.ejecutable && f.nombre === 'aguila_aprobacion_humana')?.nombre ?? fichas.find((f) => f.ejecutable)?.nombre ?? '');
  }
  pintar();
}

// Gancho para pruebas e2e y depuración desde las herramientas del WebView (como `__aguila` en la maqueta).
(window as unknown as Record<string, unknown>).__aguila = { almacen, vista };

arrancar().catch(avisarError);
