// Estilo MapLibre v8 propio y sin red: fondo + fuentes GeoJSON. Sin tiles externos, sin claves y sin
// capas `symbol` con texto (no hacen falta glifos): las etiquetas son marcadores HTML (decisión 5).
import type { Map as MapaLibre, StyleSpecification } from 'maplibre-gl';
import { token } from '../paneles/formato';

const vacia = { type: 'FeatureCollection' as const, features: [] };

export const FUENTES_DINAMICAS = ['cierres', 'rutas', 'incidentes'] as const;
export type FuenteDinamica = (typeof FUENTES_DINAMICAS)[number];

export function estiloBase(atribucion: string): StyleSpecification {
  return {
    version: 8,
    sources: {
      calles: { type: 'geojson', data: vacia, attribution: atribucion },
      cierres: { type: 'geojson', data: vacia },
      rutas: { type: 'geojson', data: vacia },
      incidentes: { type: 'geojson', data: vacia },
    },
    layers: [
      { id: 'fondo', type: 'background', paint: { 'background-color': token('--map-bg') } },
      { id: 'calles-menores', type: 'line', source: 'calles', filter: ['!', ['get', 'mayor']],
        paint: { 'line-color': token('--road-minor'), 'line-width': ['interpolate', ['linear'], ['zoom'], 12, 0.6, 17, 3] } },
      { id: 'calles-mayores', type: 'line', source: 'calles', filter: ['get', 'mayor'],
        paint: { 'line-color': token('--road-major'), 'line-width': ['interpolate', ['linear'], ['zoom'], 12, 1.4, 17, 6] } },
      { id: 'rutas', type: 'line', source: 'rutas', layout: { 'line-cap': 'round' },
        paint: { 'line-color': ['get', 'color'], 'line-width': 3.5, 'line-opacity': 0.85, 'line-dasharray': [1, 2] } },
      { id: 'cierres', type: 'line', source: 'cierres', layout: { 'line-cap': 'round' },
        paint: { 'line-color': token('--bad'), 'line-width': 7, 'line-opacity': ['case', ['get', 'confirmado'], 1, 0.5] } },
      { id: 'incidentes-pulso', type: 'circle', source: 'incidentes',
        paint: { 'circle-radius': 16, 'circle-color': 'rgba(0,0,0,0)', 'circle-stroke-color': token('--c-inc'), 'circle-stroke-width': 2, 'circle-stroke-opacity': 0.6 } },
      { id: 'incidentes', type: 'circle', source: 'incidentes',
        paint: { 'circle-radius': 9, 'circle-color': token('--c-inc'), 'circle-stroke-color': '#fff', 'circle-stroke-width': 2 } },
    ],
  };
}

/** Vuelve a leer los tokens de color tras cambiar de tema. */
export function colorearCapas(map: MapaLibre): void {
  type Propiedad = Parameters<MapaLibre['setPaintProperty']>[1];
  const pintar: [string, Propiedad, string][] = [
    ['fondo', 'background-color', '--map-bg'], ['calles-menores', 'line-color', '--road-minor'],
    ['calles-mayores', 'line-color', '--road-major'], ['cierres', 'line-color', '--bad'],
    ['incidentes', 'circle-color', '--c-inc'], ['incidentes-pulso', 'circle-stroke-color', '--c-inc'],
  ];
  for (const [capa, prop, tk] of pintar) if (map.getLayer(capa)) map.setPaintProperty(capa, prop, token(tk));
}
