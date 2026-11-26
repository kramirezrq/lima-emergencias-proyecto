// Pantalla «Doctrina»: la doctrina v2 en tabla; los valores listados en `supuestos` se resaltan.
import type { Doctrina } from '../ipc/dto';
import { esc } from './formato';

/** Aplana la doctrina en pares ruta → valor (`reglas.requiere_aprobacion` → true). */
export function aplanar(valor: unknown, ruta = ''): [string, unknown][] {
  if (valor === null || typeof valor !== 'object' || Array.isArray(valor)) return [[ruta, valor]];
  return Object.entries(valor as Record<string, unknown>).flatMap(([k, v]) => aplanar(v, ruta ? `${ruta}.${k}` : k));
}

/** `incidentes.*.demanda` cubre `incidentes.robo.demanda.policia`. */
export function esSupuesto(ruta: string, supuestos: readonly string[]): boolean {
  const partes = ruta.split('.');
  return supuestos.some((s) => {
    const patron = s.split('.');
    return patron.length <= partes.length && patron.every((p, i) => p === '*' || p === partes[i]);
  });
}

export function pintarDoctrina(el: HTMLElement, d: Doctrina): void {
  const { supuestos, respaldo_normativo, version, fecha, ...resto } = d;
  const filas = aplanar(resto).filter(([, v]) => v !== null).map(([ruta, v]) => {
    const supuesto = esSupuesto(ruta, supuestos);
    const respaldo = Object.entries(respaldo_normativo).find(([k]) => ruta === k || ruta.startsWith(`${k}.`))?.[1];
    return `<tr class="${supuesto ? 'supuesto' : ''}"><td class="mono">${esc(ruta)}</td><td class="mono">${esc(JSON.stringify(v))}</td>
      <td>${supuesto ? '<span class="tag warn">supuesto</span>' : respaldo ? `<span class="tag ok">${esc(respaldo)}</span>` : ''}</td></tr>`;
  });
  el.innerHTML = `<p class="nota">Doctrina v${version} del ${esc(fecha)}. En ámbar, los valores sin norma pública (<code>supuestos</code>); en verde, su respaldo normativo.</p>
    <div class="tw"><table><thead><tr><th>Clave</th><th>Valor</th><th>Fuente</th></tr></thead><tbody>${filas.join('')}</tbody></table></div>`;
}
