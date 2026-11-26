// Panel de alertas: unidades sin señal y reportes de campo dudosos. Solo lee el estado derivado.
import { PREFIJO_DUDOSO, reportesDudosos, textoDeResumen, unidadesSinSenal } from '../estado/alertas';
import type { Estado } from '../estado/derivar';
import { esc, mmss } from './formato';

/** Devuelve el HTML (separado de `pintarAlertas` para poder probarlo sin navegador). */
export function htmlDeAlertas(s: Estado): string {
  const sinSenal = unidadesSinSenal(s);
  const dudosos = reportesDudosos(s);
  const unidades = sinSenal.length
    ? sinSenal.map((id) => `<p class="nota aviso"><b class="mono">${esc(id)}</b> sin señal · último nodo ${s.unidades.get(id)?.nodo ?? '—'}</p>`).join('')
    : '<p class="vacio">Todas las unidades tienen señal.</p>';
  const reportes = dudosos.length
    ? dudosos.map((r) => `<p class="nota aviso"><span class="tag warn">DUDOSO</span> <b class="mono">${esc(r.unidad)}</b> · ${esc(r.categoria)} · ${esc(r.detalle.slice(PREFIJO_DUDOSO.length).trim())} · confianza ${r.confianza.toFixed(2)} (${mmss(r.t)})</p>`).join('')
    : '<p class="vacio">Sin reportes dudosos por revisar.</p>';
  const titulo = (texto: string, n: number) => `<div class="fila"><b>${texto}</b><span class="tag ${n ? 'warn' : ''}">${n}</span></div>`;
  return `${titulo('Unidades sin señal', sinSenal.length)}${unidades}${titulo('Reportes dudosos', dudosos.length)}${reportes}`;
}

export function pintarAlertas(el: HTMLElement, s: Estado): void {
  el.innerHTML = htmlDeAlertas(s);
}

/** Resumen de la barra superior: se pone ámbar cuando hay algo que revisar. */
export function pintarResumenDeAlertas(el: HTMLElement, s: Estado): void {
  el.textContent = textoDeResumen(s);
  el.classList.toggle('alerta', unidadesSinSenal(s).length + reportesDudosos(s).length > 0);
}
