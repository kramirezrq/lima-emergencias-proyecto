// Clics y teclado: cada acción llama a un comando del núcleo; el estado vuelve por eventos.
import type { Almacen } from './estado/almacen';
import { comandos } from './ipc/comandos';
import type { ActualizacionViva, Doctrina, FichaDeEscenario } from './ipc/dto';
import type { MapaDeAguila } from './mapa/capas';
import { $ } from './paneles/formato';
import { pintarDoctrina } from './paneles/doctrina';
import { formularioDeOrden, pintarComparacion, pintarRespuesta } from './paneles/metricas';
import type { FiltroDeRegistro } from './paneles/registro';
import { pintarValidacion } from './paneles/validacion';

export interface Vista {
  fichas: FichaDeEscenario[]; doctrina: Doctrina | null; seleccion: string | null; filtro: FiltroDeRegistro; mapa: MapaDeAguila | null;
}
interface Contexto {
  almacen: Almacen; vista: Vista; pintar: () => void; cargar: (nombre: string) => Promise<void>;
  reiniciar: () => Promise<void>; descargar: () => void; aplicar: (a: ActualizacionViva) => void; avisarError: (e: unknown) => void;
}

const PANTALLAS = ['consola', 'escenarios', 'metricas', 'mapa', 'doctrina'] as const;
type Pantalla = (typeof PANTALLAS)[number];

const alternar = (grupo: string, elegido: HTMLElement) => document.querySelectorAll<HTMLElement>(grupo).forEach((b) => {
  b.classList.toggle('on', b === elegido);
  b.setAttribute('aria-pressed', String(b === elegido));
});

async function abrirPantalla(c: Contexto, p: Pantalla): Promise<void> {
  PANTALLAS.forEach((x) => { $(`#vista-${x}`).hidden = x !== p; });
  if (p === 'consola') c.vista.mapa?.map.resize();
  if (p === 'mapa' && !$('#validacion').dataset.hecho) {
    pintarValidacion($('#validacion'), await comandos.validarMapa());
    $('#validacion').dataset.hecho = '1';
  }
  if (p === 'doctrina' && c.vista.doctrina) pintarDoctrina($('#doctrina'), c.vista.doctrina);
  if (p === 'metricas') {
    const nombre = c.almacen.resumen?.nombre ?? null;
    pintarRespuesta($('#respuesta'), nombre ? await comandos.metricas() : null, nombre);
    if (!$('#orden').innerHTML) $('#orden').innerHTML = formularioDeOrden(c.vista.fichas, 'cola_mayor_que_flota');
  }
}

async function accion(c: Contexto, act: string): Promise<void> {
  const reloj = c.almacen.reloj;
  switch (act) {
    // El reloj y los mensajes vuelven por `aguila://reloj` y `aguila://mensaje`, en orden.
    case 'play': {
      const id = c.almacen.exigirSesionViva();
      c.aplicar(await (reloj.corriendo ? comandos.pausar(id) : comandos.iniciar(id)));
      break;
    }
    case 'paso': c.aplicar(await comandos.avanzar(c.almacen.resumen?.tick_s ?? 5, c.almacen.exigirSesionViva())); break;
    case 'reiniciar': await c.reiniciar(); break;
    case 'descargar': c.descargar(); break;
    case 'centrar': c.vista.mapa?.centrar(); break;
    case 'tema': {
      const h = document.documentElement;
      const oscuro = h.dataset.theme ? h.dataset.theme === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
      h.dataset.theme = oscuro ? 'light' : 'dark';
      c.vista.mapa?.tema();
      c.pintar();
      break;
    }
  }
}

export function conectarControles(c: Contexto): void {
  document.addEventListener('click', (e) => {
    const b = (e.target as HTMLElement).closest<HTMLElement>('[data-act],[data-vel],[data-capa],[data-f],[data-pest],[data-uni],[data-cargar]');
    if (!b || ('disabled' in b && b.disabled)) return;
    const d = b.dataset;
    let tarea: Promise<unknown> = Promise.resolve();
    if (d.vel) tarea = (async () => { c.aplicar(await comandos.fijarVelocidad(Number(d.vel), c.almacen.exigirSesionViva())); })();
    else if (d.capa) {
      const on = b.getAttribute('aria-pressed') !== 'true';
      b.setAttribute('aria-pressed', String(on));
      b.classList.toggle('on', on);
      c.vista.mapa?.mostrar(d.capa as 'unidades', on);
    } else if (d.f) { c.vista.filtro.familia = d.f as FiltroDeRegistro['familia']; alternar('#filtros [data-f]', b); c.pintar(); }
    else if (d.pest) { alternar('.pest [data-pest]', b); tarea = abrirPantalla(c, d.pest as Pantalla); }
    else if (d.uni && !b.classList.contains('marca-mapa')) { c.vista.seleccion = c.vista.seleccion === d.uni ? null : d.uni; c.pintar(); }
    else if (d.cargar) tarea = c.cargar(d.cargar);
    else if (d.act) tarea = accion(c, d.act);
    tarea.catch(c.avisarError);
  });
  $<HTMLSelectElement>('#escenario').addEventListener('change', (e) => c.cargar((e.target as HTMLSelectElement).value).catch(c.avisarError));
  $<HTMLInputElement>('#ver-en').addEventListener('change', (e) => { c.vista.filtro.verUnidadEn = (e.target as HTMLInputElement).checked; c.pintar(); });
  $<HTMLInputElement>('#ver-json').addEventListener('change', (e) => { c.vista.filtro.verJson = (e.target as HTMLInputElement).checked; c.pintar(); });
  document.addEventListener('submit', (e) => {
    const form = e.target as HTMLFormElement;
    if (form.id !== 'form-orden') return;
    e.preventDefault();
    const datos = new FormData(form);
    comandos.compararOrden(String(datos.get('escenario')), Number(datos.get('unidades')), Number(datos.get('servicio')))
      .then((r) => pintarComparacion($('#orden-resultado'), r)).catch(c.avisarError);
  });
  document.addEventListener('keydown', (e) => {
    if (e.code !== 'Space' || /INPUT|TEXTAREA|BUTTON|SELECT/.test((e.target as HTMLElement).tagName)) return;
    if ($('#vista-consola').hidden) return;
    e.preventDefault();
    accion(c, 'play').catch(c.avisarError);
  });
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => { c.vista.mapa?.tema(); c.pintar(); });
}
