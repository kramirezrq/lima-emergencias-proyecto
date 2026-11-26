// Pantalla «Métricas»: tiempo de respuesta del escenario cargado y FIFO frente a gravedad.
import type { ComparacionDeOrden, FichaDeEscenario, MetricasDeRespuesta, ResultadoDeOrden } from '../ipc/dto';
import { esc, seg } from './formato';

export function pintarRespuesta(el: HTMLElement, m: MetricasDeRespuesta | null, escenario: string | null): void {
  if (!m || !escenario) { el.innerHTML = '<p class="vacio">Carga un escenario para ver sus tiempos de respuesta.</p>'; return; }
  const filas = m.por_incidente.map((r) => `<tr><td class="mono">${esc(r.incidente)}</td><td class="mono">${seg(r.respuesta_s)}</td></tr>`).join('');
  el.innerHTML = `<p class="nota">Primera <code>UnidadAsignada</code> menos <code>IncidenteReportado</code>, sobre el registro completo de
    <b class="mono">${esc(escenario)}</b>. ${m.incidentes_reportados} incidente(s) reportado(s).</p>
    ${filas ? `<div class="tw"><table><thead><tr><th>Incidente</th><th>Respuesta</th></tr></thead><tbody>${filas}</tbody></table></div>` : ''}
    <div class="kv"><span>Media</span><b>${seg(m.media_s)}</b></div>
    ${m.media_s == null ? '<p class="nota">Ningún incidente recibió unidad: en el Hito 0 no hay Despachador (E5).</p>' : ''}`;
}

export function formularioDeOrden(fichas: FichaDeEscenario[], elegido: string): string {
  return `<form id="form-orden" class="grupo">
    <label class="chip">Escenario <select name="escenario" class="btn">${fichas.filter((f) => f.incidentes > 0)
      .map((f) => `<option ${f.nombre === elegido ? 'selected' : ''}>${esc(f.nombre)}</option>`).join('')}</select></label>
    <label class="chip">Unidades <input class="btn num" name="unidades" type="number" min="1" max="50" step="1" value="2" required></label>
    <label class="chip">Servicio (s) <input class="btn num" name="servicio" type="number" min="1" step="1" value="300" required></label>
    <button class="btn primario" type="submit">Comparar</button></form><div id="orden-resultado" aria-live="polite"></div>`;
}

const fila = (nombre: string, r: ResultadoDeOrden, mejor: boolean) =>
  `<tr${mejor ? ' class="mejor"' : ''}><td>${nombre}</td><td class="mono">${seg(r.espera_media_s)}</td><td class="mono">${seg(r.espera_ponderada_s)}</td>
   <td class="mono">${r.atenciones.map((a) => `${esc(a.incidente)} (g${a.gravedad})`).join(' → ')}</td></tr>`;

export function pintarComparacion(el: HTMLElement, c: ComparacionDeOrden): void {
  const gana = c.por_gravedad.espera_ponderada_s < c.fifo.espera_ponderada_s;
  el.innerHTML = `<p class="nota">${c.incidentes} incidentes, ${c.unidades} unidad(es), ${c.servicio_s} s de servicio. La espera ponderada pesa cada espera por su gravedad.</p>
    <div class="tw"><table><thead><tr><th>Orden</th><th>Espera media</th><th>Espera ponderada</th><th>Orden de atención</th></tr></thead><tbody>
    ${fila('FIFO (llegada)', c.fifo, !gana)}${fila('Mayor gravedad primero', c.por_gravedad, gana)}</tbody></table></div>`;
}
