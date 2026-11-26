// Contrato de tipos: el fixture lo genera Rust (una muestra por variante de `Evento`).
// Si se agrega, quita o renombra un evento en contratos/src/evento.rs, esta prueba falla.
import { describe, expect, it } from 'vitest';
import { derivar } from '../estado/derivar';
import { FAMILIA, resumen } from '../paneles/registro';
import { leerFixture } from '../pruebas/fixtures';
import { NOMBRES_EVENTO } from './tipos';

const eventos = leerFixture('eventos.json');

describe('contrato de eventos con Rust', () => {
  it('trae exactamente los nombres de NOMBRES_EVENTO y en el mismo orden', () => {
    expect(eventos.map((m) => m.ev)).toEqual([...NOMBRES_EVENTO]);
  });

  it('cada mensaje tiene t numérico y origen', () => {
    for (const m of eventos) {
      expect(typeof m.t).toBe('number');
      expect(typeof m.origen).toBe('string');
    }
  });

  it('cada evento tiene familia en el registro y un resumen legible', () => {
    for (const m of eventos) {
      expect(FAMILIA[m.ev]).toBeDefined();
      expect(resumen(m).length).toBeGreaterThan(0);
    }
  });

  it('el reducer acepta todas las variantes sin romperse', () => {
    const s = derivar(eventos);
    expect(s.incidentes.get('INC-001')?.orden).toBe(1);
    expect(s.planes.get(1)?.estado).toBe('invalidado');
    expect(s.planes.get(1)?.motivo).toBe('vía cortada');
    expect(s.cierres.size).toBe(0);
  });

  it('los campos que lee la interfaz llegan con el nombre esperado', () => {
    const por = Object.fromEntries(eventos.map((m) => [m.ev, m as Record<string, unknown>]));
    expect(por.UnidadAsignada).toMatchObject({ unidad: 'AMB-01', incidente: 'INC-001', plan_id: 1, destino: 'CLI-03', tipo_ambulancia: 'III' });
    expect(por.CamasDisponibles).toMatchObject({ libres: { UCI: 1, EMERG: 4, GEN: 10 } });
    expect(por.PlanPropuesto).toMatchObject({ flujo: 2, demanda_total: 3, deficit: [{ incidente: 'INC-001', tipo: 'bomberos', faltan: 1 }] });
    expect(por.IncidenteReportado).toMatchObject({ id: 'INC-001', tipo: 'incendio', nodo: 6, codigo_incendio: 2 });
    expect(por.ReporteDeCampo).toMatchObject({ unidad: 'AMB-01', categoria: 'Averia', nodo: 5 });
    expect(por.ReporteDeCampo.confianza as number).toBeCloseTo(0.86, 5); // f32 de Rust
    expect(por.UnidadSinSenal).toMatchObject({ unidad: 'AMB-02', ultimo_nodo: 5, silencio_s: 35 });
  });

  it('una unidad queda sin señal hasta que la recupera (E10)', () => {
    const s = derivar(eventos);
    expect(s.unidades.get('AMB-02')?.sin_senal).toBe(false);
    expect(derivar(eventos.filter((m) => m.ev !== 'SenalRecuperada')).unidades.get('AMB-02')?.sin_senal).toBe(true);
    expect(s.reportes_de_campo).toHaveLength(1);
  });
});
