// Marcadores HTML: unidades (interpoladas entre `UnidadEn`), clínicas, distritos y etiquetas de incidentes.
import * as maplibregl from 'maplibre-gl';
import type { LonLat } from '../ipc/dto';
import { esc } from '../paneles/formato';

const reducirMovimiento = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

export function elemento(clase: string, html: string, titulo: string): HTMLElement {
  const el = document.createElement('div');
  el.className = `marca-mapa ${clase}`;
  el.innerHTML = html;
  el.title = titulo;
  return el;
}

export const etiqueta = (texto: string, clase = '') =>
  elemento(`etiqueta ${clase}`, `<span>${esc(texto)}</span>`, texto);

interface Animacion { desde: LonLat; hasta: LonLat; inicio: number; duracion: number }

/** Un marcador que se desliza hasta su nueva posición en vez de saltar (como en la maqueta). */
export class MarcadorMovil {
  readonly marcador: maplibregl.Marker;
  private actual: LonLat;
  private anim: Animacion | null = null;

  constructor(map: maplibregl.Map, el: HTMLElement, lugar: LonLat) {
    this.actual = lugar;
    this.marcador = new maplibregl.Marker({ element: el }).setLngLat(lugar).addTo(map);
  }

  moverA(destino: LonLat, duracionMs: number): void {
    if (destino[0] === this.actual[0] && destino[1] === this.actual[1]) return;
    if (reducirMovimiento() || duracionMs <= 0) { this.fijar(destino); this.anim = null; return; }
    this.anim = { desde: this.actual, hasta: destino, inicio: performance.now(), duracion: duracionMs };
  }

  /** Se llama en cada cuadro de `requestAnimationFrame`. */
  paso(ahora: number): void {
    if (!this.anim) return;
    const { desde, hasta, inicio, duracion } = this.anim;
    const f = Math.min(1, (ahora - inicio) / duracion);
    this.fijar([desde[0] + (hasta[0] - desde[0]) * f, desde[1] + (hasta[1] - desde[1]) * f]);
    if (f >= 1) this.anim = null;
  }

  get lugar(): LonLat { return this.actual; }

  quitar(): void { this.marcador.remove(); }

  private fijar(p: LonLat): void {
    this.actual = p;
    this.marcador.setLngLat(p);
  }
}

/** Pulso de los incidentes animando `paint` (sin animación si se pide movimiento reducido). */
export function animarPulso(map: maplibregl.Map, ahora: number): void {
  if (!map.getLayer('incidentes-pulso')) return;
  const f = reducirMovimiento() ? 0.4 : (ahora % 1800) / 1800;
  map.setPaintProperty('incidentes-pulso', 'circle-radius', 9 + 22 * f);
  map.setPaintProperty('incidentes-pulso', 'circle-stroke-opacity', 0.9 * (1 - f));
}
