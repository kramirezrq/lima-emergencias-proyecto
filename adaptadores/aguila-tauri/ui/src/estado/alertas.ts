// Alertas para el Comandante: se leen del estado ya derivado, sin lógica de negocio nueva.
import type { Estado } from './derivar';

/** Prefijo con el que E10 marca un reporte de baja confianza (contratos/src/evento.rs). */
export const PREFIJO_DUDOSO = 'DUDOSO:';

/** ¿El detalle de un reporte de campo viene marcado como dudoso? */
export const esDudoso = (detalle: string): boolean => detalle.startsWith(PREFIJO_DUDOSO);

/** Ids de las unidades sin señal: `UnidadSinSenal` sin una `SenalRecuperada` posterior. */
export function unidadesSinSenal(s: Estado): string[] {
  return [...s.unidades].filter(([, u]) => u.sin_senal).map(([id]) => id).sort();
}

/** Reportes de campo que E10 marcó como dudosos y que el Comandante debe revisar. */
export function reportesDudosos(s: Estado): Estado['reportes_de_campo'] {
  return s.reportes_de_campo.filter((r) => esDudoso(r.detalle));
}

/** Texto corto para la barra superior: «Sin alertas» o «⚠ 2 sin señal · 1 reporte dudoso». */
export function textoDeResumen(s: Estado): string {
  const sinSenal = unidadesSinSenal(s).length;
  const dudosos = reportesDudosos(s).length;
  if (!sinSenal && !dudosos) return 'Sin alertas';
  const partes: string[] = [];
  if (sinSenal) partes.push(`${sinSenal} sin señal`);
  if (dudosos) partes.push(`${dudosos} ${dudosos === 1 ? 'reporte dudoso' : 'reportes dudosos'}`);
  return `⚠ ${partes.join(' · ')}`;
}
