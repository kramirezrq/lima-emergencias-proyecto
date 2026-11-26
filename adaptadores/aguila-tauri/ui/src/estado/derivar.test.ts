import { describe, expect, it } from 'vitest';
import type { Mensaje } from '../ipc/tipos';
import { leerFixture } from '../pruebas/fixtures';
import { derivar, incidentesEnOrden, ordenar, planPendiente } from './derivar';

const m = (t: number, e: Record<string, unknown>, origen = 'prueba') => ({ t, origen, ...e }) as unknown as Mensaje;
const incidente = (t: number, id: string, gravedad = 3) =>
  m(t, { ev: 'IncidenteReportado', id, tipo: 'robo', nodo: 1, distrito: 'Surco', gravedad, nivel_emergencia: 1 });

describe('derivar', () => {
  it('sin mensajes deja las unidades libres', () => {
    const s = derivar([], ['AMB-01']);
    expect(s.unidades.get('AMB-01')?.incidente).toBeNull();
    expect(s.incidentes.size).toBe(0);
  });

  it('ordena por t y, a igual t, respeta la llegada', () => {
    const a = m(5, { ev: 'LlamadaDescartada', motivo: 'a' });
    const b = m(5, { ev: 'LlamadaDescartada', motivo: 'b' });
    expect(ordenar([m(9, { ev: 'LlamadaDescartada', motivo: 'c' }), a, b]).map((x) => (x as { motivo: string }).motivo)).toEqual(['a', 'b', 'c']);
  });

  it('el tiempo de respuesta cuenta hasta la primera unidad', () => {
    const asignada = (t: number, unidad: string) => m(t, { ev: 'UnidadAsignada', unidad, incidente: 'INC-1' });
    const s = derivar([incidente(10, 'INC-1'), asignada(40, 'AMB-01'), asignada(50, 'BOM-01')]);
    expect(s.respuesta.get('INC-1')).toBe(30);
    expect(s.unidades.get('BOM-01')?.incidente).toBe('INC-1');
  });

  it('PrioridadIncidente fija el orden de atención', () => {
    const s = derivar([incidente(1, 'INC-1'), incidente(2, 'INC-2', 5),
      m(3, { ev: 'PrioridadIncidente', id: 'INC-2', prioridad_base: 5, prioridad: 1, orden: 1 }),
      m(3, { ev: 'PrioridadIncidente', id: 'INC-1', prioridad_base: 3, prioridad: 0.6, orden: 2 })]);
    expect(incidentesEnOrden(s).map((i) => i.id)).toEqual(['INC-2', 'INC-1']);
  });

  it('sigue el ciclo de vida de los planes', () => {
    const plan = (id: number) => m(20, { ev: 'PlanPropuesto', plan_id: id, asignaciones: [], flujo: 1, demanda_total: 2, deficit: [] });
    let s = derivar([plan(1), plan(2)]);
    expect(planPendiente(s)?.plan_id).toBe(2);
    s = derivar([plan(1), plan(2), m(25, { ev: 'PlanRechazado', plan_id: 2, motivo: 'ruta riesgosa' }), m(26, { ev: 'PlanAprobado', plan_id: 1 })]);
    expect(planPendiente(s)).toBeUndefined();
    expect(s.planes.get(1)?.estado).toBe('aprobado');
    expect(s.planes.get(2)).toMatchObject({ estado: 'rechazado', motivo: 'ruta riesgosa', t_decision: 25 });
  });

  it('una calle se cierra, se confirma y se reabre', () => {
    const orden = m(60, { ev: 'OrdenCierre', arista: 3, motivo: 'x', emisor: 'MML' });
    const cerrada = m(62, { ev: 'CalleCerrada', arista: 3, motivo: 'x', emisor: 'MML', latencia_s: 2, confiabilidad: 0.9 });
    expect(derivar([orden]).cierres.get(3)?.confirmado).toBe(false);
    expect(derivar([orden, cerrada]).cierres.get(3)?.confirmado).toBe(true);
    expect(derivar([orden, cerrada, m(90, { ev: 'CalleReabierta', arista: 3 })]).cierres.size).toBe(0);
  });

  it('una ráfaga de UnidadEn deja la última posición', () => {
    const rafaga = Array.from({ length: 500 }, (_, i) => m(i, { ev: 'UnidadEn', unidad: 'AMB-01', nodo: i % 12, restante_m: 500 - i }));
    const u = derivar(rafaga).unidades.get('AMB-01');
    expect(u).toMatchObject({ nodo: 499 % 12, restante_m: 1, t_posicion: 499 });
  });

  it('no muta los mensajes de entrada', () => {
    const entrada = [m(0, { ev: 'CamasDisponibles', clinica: 'CLI-03', libres: { UCI: 1, EMERG: 4, GEN: 10 } })];
    const copia = structuredClone(entrada);
    derivar(entrada).camas.get('CLI-03')!.UCI = 0;
    expect(entrada).toEqual(copia);
  });
});

describe('integración dorada: el estado coincide con el registro del simulador', () => {
  it('incendio_con_heridos', () => {
    const s = derivar(leerFixture('incendio_con_heridos.registro.json'));
    expect(incidentesEnOrden(s).map((i) => [i.id, i.orden, i.prioridad_base])).toEqual([['INC-001', 1, 5]]);
    expect(s.camas.get('CLI-03')).toEqual({ UCI: 0, EMERG: 4, GEN: 10 });
    expect(s.reservas).toHaveLength(1);
    expect(s.reservas[0]).toMatchObject({ clinica: 'CLI-03', incidente: 'INC-001', t: 40 });
    expect(s.derivaciones).toEqual([{ t: 45, de: 'CLI-03', a: 'CLI-05', motivo: expect.stringContaining('sin cupo') }]);
    expect(s.planes.size).toBe(0);
    expect(s.respuesta.size).toBe(0);
  });

  it('destino_sin_camas_deriva', () => {
    const registro = leerFixture('destino_sin_camas_deriva.registro.json');
    const s = derivar(registro);
    expect(s.derivaciones.length).toBe(registro.filter((x) => x.ev === 'Derivacion').length);
    expect(s.reservas.length).toBe(registro.filter((x) => x.ev === 'CamaReservada').length);
    const ultimas = registro.filter((x) => x.ev === 'CamasDisponibles').pop();
    if (ultimas?.ev === 'CamasDisponibles') expect(s.camas.get(ultimas.clinica)).toEqual(ultimas.libres);
  });
});
