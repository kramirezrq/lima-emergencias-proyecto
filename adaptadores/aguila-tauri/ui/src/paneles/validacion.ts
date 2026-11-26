// Pantalla «Mapa»: validación de datos/mapa_surco.json y rutas de cada zona a cada clínica.
import type { ValidacionDelMapa } from '../ipc/dto';
import { esc, mmss } from './formato';

export function pintarValidacion(el: HTMLElement, v: ValidacionDelMapa): void {
  const sinCamino = v.rutas.filter((r) => r.costo_s == null).length;
  el.innerHTML = `<div class="kv grande">
      <span>Mapa válido y conexo</span><b>${v.valido ? '<span class="tag ok">sí</span>' : `<span class="tag bad">no: ${esc(v.error)}</span>`}</b>
      <span>Nodos</span><b>${v.nodos.toLocaleString('es-PE')}</b>
      <span>Aristas</span><b>${v.aristas.toLocaleString('es-PE')} (${v.aristas_cerradas} cerradas)</b>
      <span>Rutas zona → clínica</span><b>${v.rutas.length - sinCamino} de ${v.rutas.length}</b></div>
    <div class="tw"><table><thead><tr><th>Zona</th><th>Clínica</th><th>Tiempo</th><th>Nodos de la ruta</th></tr></thead><tbody>
    ${v.rutas.map((r) => `<tr><td>${esc(r.distrito)} <small class="mono">#${r.zona}</small></td><td>${esc(r.nombre_clinica)} <small class="mono">${esc(r.clinica)}</small></td>
      <td class="mono">${r.costo_s == null ? '<span class="tag bad">sin camino</span>' : mmss(r.costo_s)}</td><td class="mono">${r.nodos}</td></tr>`).join('')}
    </tbody></table></div>
    <p class="nota">Rutas con <code>GrafoDeLima</code> (petgraph, Dijkstra) sobre las calles abiertas.</p>`;
}
