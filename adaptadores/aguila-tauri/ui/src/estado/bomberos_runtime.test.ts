// Replay del puerto real: no acredita un clic ni el mapa nativo de Windows.
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { Almacen } from './almacen';
import { SincronizacionViva } from './sincronizacion';
import type { ActualizacionViva, EstadoDeSesion } from '../ipc/dto';

interface CapturaBomberos {
  origen: string; inicial: EstadoDeSesion;
  pasos: { accion: string; respuesta: ActualizacionViva }[];
}
const e: CapturaBomberos = JSON.parse(readFileSync(new URL('../fixtures/runtime-bomberos.json', import.meta.url), 'utf8'));
it('reproduce órdenes y detención de Bomberos reales sin inventar telemetría en UI', () => {
  expect(e.origen).toContain('mismo puerto SesionViva');
  expect(e.origen).toContain('no es clic nativo');
  const a = new Almacen(); const s = new SincronizacionViva(a); s.instalar(e.inicial);
  s.recibir(e.pasos[0]!.respuesta);
  expect(a.mensajes.filter((m) => m.ev === 'UnidadAsignada')).toHaveLength(0);
  s.recibir(e.pasos[1]!.respuesta); s.recibir(e.pasos[2]!.respuesta);
  const ordenes = a.mensajes.filter((m) => m.ev === 'UnidadAsignada');
  expect(ordenes.length).toBeGreaterThan(0);
  expect(ordenes.every((m) => m.origen === 'despachador' && m.unidad.startsWith('BOM-'))).toBe(true);
  expect(a.mensajes.some((m) => m.ev === 'UnidadEn' && m.restante_m > 0)).toBe(true);
  s.recibir(e.pasos[3]!.respuesta);
  expect(a.estado.planes.get(1)?.estado).toBe('invalidado');
  const antes = new Map(a.estado.unidades); const n = a.mensajes.length;
  s.recibir(e.pasos[4]!.respuesta);
  expect(a.mensajes.slice(n).filter((m) => m.ev === 'UnidadAsignada' || (m.ev === 'UnidadEn' && m.restante_m > 0))).toEqual([]);
  for (const [id, u] of a.estado.unidades) {
    expect(u.nodo).toBe(antes.get(id)?.nodo);
    expect(u.restante_m).toBe(0); // Telemetría estacionaria legítima; no ocultar UnidadEn.
  }
  expect(a.estado.planes.get(2)?.estado).toBe('propuesto');
});
