// Catálogo vivo: sólo se habilitan las composiciones de agentes reales disponibles.
import type { FichaDeEscenario } from '../ipc/dto';
import { esc, mmss } from './formato';

export function pintarEscenarios(el: HTMLElement, fichas: FichaDeEscenario[], cargado: string | null): void {
  const ejecutables = fichas.filter((f) => f.ejecutable).length;
  el.innerHTML = `<p class="nota">${fichas.length} escenarios en el catálogo; ${ejecutables} admiten ejecución viva con agentes reales.
    Los no disponibles permanecen deshabilitados; no se sustituyen por falsos. Las decisiones de aprobación las toma la persona.</p>
    <div class="tw"><table><thead><tr><th>Escenario</th><th>Estado</th><th>Incidentes</th><th>Unidades</th><th>Duración</th><th></th></tr></thead><tbody>
    ${fichas.map((f) => `<tr${f.nombre === cargado ? ' class="actual"' : ''}><td class="mono">${esc(f.nombre)}</td>
      <td>${f.ejecutable ? '<span class="tag ok">ejecutable</span>' : `<span class="tag warn">requiere: ${esc(f.requiere.join(', '))}</span>`}</td>
      <td class="mono">${f.incidentes}</td><td class="mono">${f.unidades}</td><td class="mono">${mmss(f.duracion_s)}</td>
      <td>${f.ejecutable ? `<button class="btn ${f.nombre === cargado ? 'on' : 'primario'}" data-cargar="${esc(f.nombre)}">${f.nombre === cargado ? 'Cargado' : 'Cargar vivo'}</button>` : ''}</td></tr>`).join('')}
    </tbody></table></div>`;
}

export function opcionesDeEscenario(sel: HTMLSelectElement, fichas: FichaDeEscenario[], cargado: string | null): void {
  sel.innerHTML = fichas.map((f) => `<option value="${esc(f.nombre)}" ${f.ejecutable ? '' : 'disabled'} ${f.nombre === cargado ? 'selected' : ''}>
    ${esc(f.nombre)}${f.ejecutable ? '' : ' · requiere agentes'}</option>`).join('');
}
