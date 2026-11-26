// Panel del plan: muestra el plan propuesto y los botones sí / no del Comandante.
// Las decisiones las valida el núcleo (PuertoComandante); aquí solo se dibuja y se pide el motivo.
import type { Doctrina } from '../ipc/dto';
import { planPendiente, type Estado, type PlanVista } from '../estado/derivar';
import { esc, mmss } from './formato';
import { envioDeDecision } from './envio';

export interface ConexionDelPlan { viva: boolean; enviando: boolean; fallada?: boolean }
const SOLO_LECTURA = 'Registro histórico o sesión no disponible: las decisiones están deshabilitadas.';

export type AccionConMotivo = 'rechazar' | 'invalidar';
export interface FormularioAbierto { accion: AccionConMotivo; planId: number }

// Formulario de motivo que está abierto (rechazar e invalidar exigen motivo); null = ninguno.
let abierto: FormularioAbierto | null = null;
export const formularioAbierto = (): FormularioAbierto | null => abierto;
export function abrirFormulario(f: FormularioAbierto | null): void { abierto = f; }

function lista(p: PlanVista): string {
  return p.asignaciones.map((a) => `<div class="asig"><b class="mono">${esc(a.unidad)}</b><span class="tag">${esc(a.incidente)}</span>
    <small>${a.tipo_ambulancia ? `ambulancia tipo ${esc(a.tipo_ambulancia)}` : ''}</small></div>`).join('');
}

function tarjeta(p: PlanVista, ahora: number): string {
  const pct = p.demanda_total ? (p.flujo / p.demanda_total) * 100 : 0;
  const deficit = p.deficit.map((d) => `<div class="def" role="alert">Déficit en ${esc(d.incidente)}: faltan ${d.faltan} ${esc(d.tipo)}</div>`).join('');
  return `<div class="cab"><b class="mono">Plan #${p.plan_id}</b><span class="tag">${p.estado} · hace ${mmss(ahora - p.t_propuesto)}</span></div>
    <div class="medidor" role="img" aria-label="flujo ${p.flujo} de ${p.demanda_total}"><i style="width:${pct}%"></i></div>
    <div class="fila"><span>Cubre <b class="mono">${p.flujo}</b> de <b class="mono">${p.demanda_total}</b> unidades pedidas</span></div>${deficit}${lista(p)}`;
}

// Un plan propuesto se aprueba o se rechaza; uno aprobado solo se invalida si la doctrina lo permite.
function botones(pendiente: PlanVista | undefined, aprobado: PlanVista | undefined, doctrina: Doctrina | null): string {
  if (pendiente) {
    const id = pendiente.plan_id;
    return `<button class="btn ok" data-dec="aprobar" data-plan="${id}">Aprobar plan</button><button class="btn bad" data-dec="rechazar" data-plan="${id}">Rechazar…</button>`;
  }
  if (aprobado && doctrina?.reglas.permitir_invalidar_plan_aprobado) {
    return `<button class="btn bad" data-dec="invalidar" data-plan="${aprobado.plan_id}">Invalidar plan…</button>`;
  }
  return '';
}

// Rechazar e invalidar piden el motivo. La validación (motivo vacío, doctrina) la hace el núcleo.
function formulario(f: FormularioAbierto | null, actual: PlanVista | undefined): string {
  if (!f || !actual || f.planId !== actual.plan_id) return '';
  const nombre = f.accion === 'rechazar' ? 'rechazo' : 'invalidación';
  return `<div class="motivo"><label for="motivo-plan">Motivo del ${nombre} (obligatorio)</label>
    <input id="motivo-plan" type="text" maxlength="140" autocomplete="off">
    <div class="acciones"><button class="btn bad" data-dec="confirmar" data-plan="${f.planId}">Confirmar ${nombre}</button><button class="btn" data-dec="cancelar">Cancelar</button></div></div>`;
}

/** Devuelve el HTML del panel (separado de `pintarPlan` para poder probarlo sin navegador). */
export function htmlDePlan(s: Estado, ahora: number, doctrina: Doctrina | null, form: FormularioAbierto | null, conexion: ConexionDelPlan = { viva: false, enviando: false }): string {
  const planes = [...s.planes.values()];
  const pendiente = planPendiente(s);
  const aprobado = planes.filter((p) => p.estado === 'aprobado').pop();
  const actual = pendiente ?? aprobado;
  const historial = planes.length
    ? `<div class="hist"><b>Historial</b>${planes.map((p) => `<div><span>Plan ${p.plan_id}${p.motivo ? ` · ${esc(p.motivo)}` : ''}</span>
      <span class="tag ${p.estado === 'aprobado' ? 'ok' : p.estado === 'propuesto' ? 'info' : 'bad'}">${p.estado}</span></div>`).join('')}</div>`
    : '';
  const bloqueada = !conexion.viva || conexion.enviando;
  const bloquear = (html: string) => bloqueada ? html.replace(/<button /g, '<button disabled ') : html;
  const acciones = bloquear(botones(pendiente, aprobado, doctrina));
  const aviso = conexion.fallada ? 'Sesión fallada: reinicie antes de enviar otra decisión o avanzar el reloj.' : !conexion.viva ? SOLO_LECTURA : conexion.enviando
    ? 'Enviando decisión; se espera el recibo del ejecutor. No cierre esta operación como aprobada todavía.'
    : 'Sesión viva: el Sí/No viaja al bus y al Despachador. El movimiento se confirma con los eventos de la unidad.';
  return (actual ? tarjeta(actual, ahora) : '<p class="vacio">Sin plan pendiente. El Despachador (E5) propondrá uno cuando haya incidentes y unidades libres.</p>')
    + (acciones ? `<div class="acciones">${acciones}</div>` : '')
    + bloquear(formulario(form, actual))
    + `<p class="nota" role="status">${aviso}</p>` + historial;
}

export function pintarPlan(el: HTMLElement, s: Estado, ahora: number, doctrina: Doctrina | null, viva = false, fallada = false): void {
  // El panel se redibuja con cada evento: guardamos lo que la persona iba escribiendo.
  const antes = el.querySelector<HTMLInputElement>('#motivo-plan');
  const texto = antes?.value ?? '';
  const enfocado = antes !== null && document.activeElement === antes;
  el.innerHTML = htmlDePlan(s, ahora, doctrina, abierto, { viva, fallada, enviando: envioDeDecision.ocupada });
  const nuevo = el.querySelector<HTMLInputElement>('#motivo-plan');
  if (!nuevo) return;
  nuevo.value = texto;
  if (enfocado) { nuevo.focus(); nuevo.setSelectionRange(texto.length, texto.length); }
}
