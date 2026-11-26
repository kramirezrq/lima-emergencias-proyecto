// Formato y escape de texto para los paneles (todo el HTML pasa por `esc`).

export const esc = (s: unknown): string =>
  String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c] ?? c);

/** Segundos a mm:ss. */
export const mmss = (s: number): string => {
  const n = Math.max(0, Math.round(s));
  return `${String(Math.floor(n / 60)).padStart(2, '0')}:${String(n % 60).padStart(2, '0')}`;
};

export const seg = (s: number | null | undefined, decimales = 1): string =>
  s == null ? '—' : `${s.toLocaleString('es-PE', { minimumFractionDigits: decimales, maximumFractionDigits: decimales })} s`;

export const COLOR_UNIDAD: Record<string, string> = {
  bomberos: 'var(--c-bom)', ambulancia: 'var(--c-amb)', policia: 'var(--c-pat)', serenazgo: 'var(--c-ser)',
};
export const LETRA_UNIDAD: Record<string, string> = { bomberos: 'B', ambulancia: 'A', policia: 'P', serenazgo: 'S' };

/** Lee un token de color de :root (para MapLibre, que no entiende `var(--x)`). */
export const token = (nombre: string): string =>
  getComputedStyle(document.documentElement).getPropertyValue(nombre).trim() || '#888';

export const $ = <T extends HTMLElement = HTMLElement>(sel: string, raiz: ParentNode = document): T => {
  const el = raiz.querySelector<T>(sel);
  if (!el) throw new Error(`falta ${sel} en index.html`);
  return el;
};
