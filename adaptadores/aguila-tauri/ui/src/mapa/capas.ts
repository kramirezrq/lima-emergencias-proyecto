// El mapa de la consola: fondo de Surco (estático) y capas del escenario que cambian con los eventos.
import * as maplibregl from 'maplibre-gl';
import type { GeoJSONSource } from 'maplibre-gl';
import 'maplibre-gl/dist/maplibre-gl.css';
import workerUrl from 'maplibre-gl/dist/maplibre-gl-worker.mjs?url';
import type { CapasDelMapa, LonLat, Reloj, ResumenDeEscenario } from '../ipc/dto';
import type { Estado } from '../estado/derivar';
import { reportesDudosos } from '../estado/alertas';
import { COLOR_UNIDAD, LETRA_UNIDAD, esc, token } from '../paneles/formato';
import { colorearCapas, estiloBase, type FuenteDinamica } from './estilo';
import { animarPulso, elemento, etiqueta, MarcadorMovil } from './marcadores';

// MapLibre 6 arma la URL de su worker con `import.meta.url`, que con `tauri://` no es http(s):
// se la damos ya resuelta por Vite (mismo origen, permitido por la CSP `worker-src 'self' blob:`).
maplibregl.setWorkerUrl(workerUrl);

type Rasgo = { type: 'Feature'; geometry: { type: string; coordinates: unknown }; properties: Record<string, unknown> };
type DatosGeo = Parameters<GeoJSONSource['setData']>[0];
const coleccion = (features: Rasgo[]) => ({ type: 'FeatureCollection', features }) as unknown as DatosGeo;

export class MapaDeAguila {
  readonly map: maplibregl.Map;
  private readonly listo: Promise<void>;
  private unidades = new Map<string, MarcadorMovil>();
  private fijos: maplibregl.Marker[] = [];
  private etiquetasIncidente = new Map<string, maplibregl.Marker>();
  private dudosos = new Map<string, maplibregl.Marker>();
  private resumen: ResumenDeEscenario | null = null;

  constructor(contenedor: HTMLElement, private alElegirUnidad: (id: string) => void, alFallar: (e: unknown) => void) {
    this.map = new maplibregl.Map({
      container: contenedor, style: estiloBase('© OpenStreetMap contributors'), center: [-76.98, -12.09], zoom: 13,
      attributionControl: false, dragRotate: false, pitchWithRotate: false,
    });
    this.map.addControl(new maplibregl.NavigationControl({ showCompass: false }), 'top-right');
    this.map.addControl(new maplibregl.AttributionControl({ compact: false }), 'bottom-right');
    this.map.addControl(new maplibregl.ScaleControl({ unit: 'metric' }), 'bottom-right');
    this.listo = new Promise((ok) => this.map.once('load', () => ok()));
    this.map.on('error', (e) => alFallar(`Mapa: ${e.error?.message ?? e.error}`));
    // La animación arranca tras `load`: cambiar `paint` antes deja el estilo «sucio» y `load` no llega nunca.
    let ultimoPulso = 0;
    const bucle = (ahora: number) => {
      this.unidades.forEach((u) => u.paso(ahora));
      if (ahora - ultimoPulso > 33) { animarPulso(this.map, ahora); ultimoPulso = ahora; }
      requestAnimationFrame(bucle);
    };
    this.listo.then(() => requestAnimationFrame(bucle));
  }

  async cargarFondo(capas: CapasDelMapa): Promise<void> {
    await this.listo;
    (this.map.getSource('calles') as GeoJSONSource).setData(capas.calles as unknown as DatosGeo);
    for (const z of capas.zonas.features as Rasgo[]) {
      const [lon, lat] = z.geometry.coordinates as LonLat;
      new maplibregl.Marker({ element: etiqueta(String(z.properties.distrito), 'distrito') }).setLngLat([lon, lat]).addTo(this.map);
    }
    if (!this.resumen) this.map.fitBounds(capas.limites, { padding: 30, duration: 0 });
  }

  async nuevaSesion(r: ResumenDeEscenario): Promise<void> {
    await this.listo;
    this.resumen = r;
    this.unidades.forEach((u) => u.quitar());
    this.unidades.clear();
    this.fijos.forEach((m) => m.remove());
    this.etiquetasIncidente.forEach((m) => m.remove());
    this.etiquetasIncidente.clear();
    this.dudosos.forEach((m) => m.remove());
    this.dudosos.clear();
    this.fijos = r.clinicas.filter((c) => c.lon_lat).map((c) => new maplibregl.Marker({
      element: elemento('clinica', `<i>+</i><span>${esc(c.id)}</span>`, `${c.nombre} (${c.id})`),
    }).setLngLat(c.lon_lat as LonLat).addTo(this.map));
    for (const u of r.unidades) {
      if (!u.lon_lat) continue;
      const el = elemento('unidad', `<i style="background:${COLOR_UNIDAD[u.tipo]}">${LETRA_UNIDAD[u.tipo]}</i><span>${esc(u.id)}</span>`, `${u.id} · ${u.tipo}`);
      el.dataset.uni = u.id;
      el.addEventListener('click', (e) => { e.stopPropagation(); this.alElegirUnidad(u.id); });
      this.unidades.set(u.id, new MarcadorMovil(this.map, el, u.lon_lat));
    }
    this.centrar();
  }

  centrar(): void {
    const puntos = Object.values(this.resumen?.nodos ?? {});
    if (!puntos.length) return;
    const caja = puntos.reduce((b, p) => b.extend(p), new maplibregl.LngLatBounds(puntos[0], puntos[0]));
    this.map.fitBounds(caja, { padding: 90, maxZoom: 16, duration: 0 });
  }

  actualizar(s: Estado, reloj: Reloj, seleccion: string | null): void {
    const r = this.resumen;
    if (!r || !this.map.isStyleLoaded()) return;
    const lugar = (nodo: number | null | undefined): LonLat | null => (nodo == null ? null : r.nodos[String(nodo)] ?? null);
    const pasoMs = Math.min(2000, Math.max(200, (r.tick_s / Math.max(reloj.velocidad, 0.1)) * 1000));
    for (const u of r.unidades) {
      const marcador = this.unidades.get(u.id);
      const destino = lugar(s.unidades.get(u.id)?.nodo) ?? u.lon_lat;
      if (marcador && destino) marcador.moverA(destino, reloj.corriendo ? pasoMs : 0);
      marcador?.marcador.getElement().classList.toggle('sel', seleccion === u.id);
      marcador?.marcador.getElement().classList.toggle('averiada', Boolean(s.unidades.get(u.id)?.averiada));
      marcador?.marcador.getElement().classList.toggle('sin-senal', Boolean(s.unidades.get(u.id)?.sin_senal));
    }
    const incidentes = [...s.incidentes.values()].flatMap((i) => {
      const p = lugar(i.nodo);
      return p ? [{ i, p }] : [];
    });
    this.fijar('incidentes', incidentes.map(({ i, p }) => punto(p, { id: i.id, gravedad: i.gravedad })));
    this.etiquetarIncidentes(incidentes.map(({ i, p }) => [i.id, p]));
    this.marcarDudosos(reportesDudosos(s).flatMap((x, n) => {
      const p = lugar(x.nodo);
      return p ? [[`${x.unidad}@${x.t}#${n}`, p, `${x.unidad}: ${x.detalle}`] as const] : [];
    }));
    this.fijar('cierres', [...s.cierres.values()].flatMap((c) => {
      const extremos = r.aristas[String(c.arista)]?.map((n) => lugar(n));
      return extremos?.every(Boolean) ? [linea(extremos as LonLat[], { arista: c.arista, confirmado: c.confirmado })] : [];
    }));
    this.fijar('rutas', [...s.unidades.entries()].flatMap(([id, v]) => {
      const desde = this.unidades.get(id)?.lugar;
      const hasta = lugar(s.incidentes.get(v.incidente ?? '')?.nodo);
      const tipo = r.unidades.find((u) => u.id === id)?.tipo ?? 'policia';
      return desde && hasta ? [linea([desde, hasta], { unidad: id, color: token(COLOR_UNIDAD[tipo].slice(4, -1)) })] : [];
    }));
  }

  mostrar(capa: 'unidades' | 'rutas' | 'cierres' | 'clinicas' | 'distritos', visible: boolean): void {
    this.map.getContainer().classList.toggle(`sin-${capa}`, !visible);
    const capas = capa === 'rutas' ? ['rutas'] : capa === 'cierres' ? ['cierres'] : [];
    capas.forEach((id) => this.map.setLayoutProperty(id, 'visibility', visible ? 'visible' : 'none'));
  }

  tema(): void { if (this.map.isStyleLoaded()) colorearCapas(this.map); }

  private fijar(fuente: FuenteDinamica, rasgos: Rasgo[]): void {
    (this.map.getSource(fuente) as GeoJSONSource | undefined)?.setData(coleccion(rasgos));
  }

  // Reportes de campo dudosos: un «?» en el nodo donde ocurrieron, para que el Comandante los revise.
  private marcarDudosos(lista: (readonly [string, LonLat, string])[]): void {
    for (const [clave, p, texto] of lista) {
      if (this.dudosos.has(clave)) continue;
      const el = elemento('dudoso', '<i>?</i>', texto);
      this.dudosos.set(clave, new maplibregl.Marker({ element: el, offset: [14, -14] }).setLngLat(p).addTo(this.map));
    }
    const vivos = new Set(lista.map(([clave]) => clave));
    for (const [clave, m] of this.dudosos) if (!vivos.has(clave)) { m.remove(); this.dudosos.delete(clave); }
  }

  private etiquetarIncidentes(lista: [string, LonLat][]): void {
    for (const [id, p] of lista) {
      if (this.etiquetasIncidente.has(id)) continue;
      const m = new maplibregl.Marker({ element: etiqueta(id, 'incidente'), offset: [0, -20] }).setLngLat(p).addTo(this.map);
      this.etiquetasIncidente.set(id, m);
    }
    const vivos = new Set(lista.map(([id]) => id));
    for (const [id, m] of this.etiquetasIncidente) if (!vivos.has(id)) { m.remove(); this.etiquetasIncidente.delete(id); }
  }
}

const punto = (p: LonLat, properties: Record<string, unknown>): Rasgo =>
  ({ type: 'Feature', geometry: { type: 'Point', coordinates: p }, properties });
const linea = (ps: LonLat[], properties: Record<string, unknown>): Rasgo =>
  ({ type: 'Feature', geometry: { type: 'LineString', coordinates: ps }, properties });
