// Replay de DTOs y eventos reales capturados: NO demuestra un clic o pintado nativo de laptop.
import { describe, expect, it } from 'vitest';
import { Almacen } from './almacen';
import { SincronizacionViva } from './sincronizacion';
import { htmlDeAlertas } from '../paneles/alertas';
import { htmlDePlan } from '../paneles/plan';
import { pintarUnidades } from '../paneles/consola';
import { pintarRegistro } from '../paneles/registro';
import { captura, escenarioCapturado, paqueteCapturado, respuestaCapturada, snapshotCapturado,
  type EscenarioCapturado } from '../pruebas/runtime_capturado';

const medico = escenarioCapturado('aguila_aprobacion_humana');
const alertas = escenarioCapturado('aguila_alertas_en_vivo');
const iniciar = (e: EscenarioCapturado) => {
  const a = new Almacen(); const s = new SincronizacionViva(a); s.instalar(e.inicial); return { a, s };
};
const ordenes = (a: Almacen) => a.mensajes.filter((m) => m.ev === 'UnidadAsignada');
const mover = (a: Almacen) => a.mensajes.filter((m) => m.ev === 'UnidadEn' && m.restante_m > 0);
const htmlPlan = (a: Almacen) => htmlDePlan(a.estado, a.reloj.t, null, null, { viva: a.viva, enviando: false });

function reproducir(e: EscenarioCapturado, indices: number[]) {
  const { a, s } = iniciar(e);
  for (const i of indices) s.recibir(paqueteCapturado(e, i));
  return { a, s };
}

function htmlRegistro(a: Almacen): string {
  const el = { innerHTML: '' } as HTMLElement;
  pintarRegistro(el, a.mensajes, { familia: 'todos', verUnidadEn: true, verJson: false });
  return el.innerHTML;
}

describe('replay UI del runtime real SesionViva, sin clic nativo', () => {
  it('fija el origen y acepta snapshots, errores, cierres y paquetes del contrato capturado', () => {
    expect(captura.schema).toBe(1); expect(captura.origen).toContain('mismo puerto SesionViva');
    expect(captura.origen).toContain('no es clic nativo');
    for (const e of captura.escenarios) {
      const { a, s } = iniciar(e);
      expect(a.sesionId).toBe(e.inicial.resumen.sesion_id);
      expect(e.inicial.fallada).toBe(false); expect(e.inicial.resumen.modo).toBe('vivo');
      for (const p of e.pasos) {
        const r = p.respuesta;
        if ('error' in r) { expect(r.error.length).toBeGreaterThan(0); continue; }
        if ('cerrada' in r) { expect(r.cerrada).toBe(true); expect(r.mensajes).toBe(a.mensajes.length); continue; }
        if ('resumen' in r) { s.comenzar(); s.instalar(r); continue; }
        expect(r.desde).toBe(a.mensajes.length);
        s.recibir(r); const n = a.mensajes.length;
        expect(s.recibir(r)).toBe(false); expect(a.mensajes.length).toBe(n);
      }
    }
  });

  it('la captura anterior al Sí y tras el rechazo no contiene órdenes ni movimiento', () => {
    const { a, s } = iniciar(medico);
    s.recibir(paqueteCapturado(medico, 0, 'avanzar'));
    expect(ordenes(a)).toHaveLength(0); expect(mover(a)).toHaveLength(0);
    expect(a.reloj.corriendo).toBe(false); expect(htmlPlan(a)).toContain('data-dec="aprobar" data-plan="1"');
    s.recibir(paqueteCapturado(medico, 1, 'rechazar'));
    expect(a.estado.planes.get(1)?.estado).toBe('rechazado');
    expect(a.estado.planes.get(2)?.estado).toBe('propuesto');
    expect(ordenes(a)).toHaveLength(0); expect(mover(a)).toHaveLength(0);
    expect(respuestaCapturada(medico, 2, 'aprobar')).toMatchObject({ error: expect.stringContaining('ya no está propuesto') });
    expect(htmlPlan(a)).toContain('data-dec="aprobar" data-plan="2"');
  });

  it('aprobar llega de Comandante a E5 y mueve la AMB real sin duplicar recibo/evento', () => {
    const { a, s } = reproducir(medico, [0, 1]);
    const r = paqueteCapturado(medico, 3, 'aprobar'); s.recibir(r); s.recibir(r);
    expect(a.mensajes.filter((m) => m.ev === 'PlanAprobado')).toMatchObject([{ origen: 'comandante', plan_id: 2 }]);
    expect(ordenes(a)).toMatchObject([{ origen: 'despachador', unidad: 'AMB-01', plan_id: 2 }]);
    expect(a.reloj.corriendo).toBe(true);
    s.recibir(paqueteCapturado(medico, 4, 'avanzar'));
    expect(mover(a)).toMatchObject([{ origen: 'AMB-01', unidad: 'AMB-01' }]);
    expect(a.estado.unidades.get('AMB-01')?.restante_m).toBeGreaterThan(0);
    const el = { innerHTML: '' } as HTMLElement;
    pintarUnidades(el, a.estado, a.resumen, null);
    expect(el.innerHTML).toContain('Asignada'); expect(el.innerHTML).toContain('INC-HUMANO');
  });

  it('invalidar cambia el plan y el avance posterior capturado ya no mueve esa ejecución', () => {
    const { a, s } = reproducir(medico, [0, 1, 3, 4, 5]);
    expect(a.estado.planes.get(2)?.estado).toBe('invalidado');
    expect(a.mensajes.filter((m) => m.ev === 'PlanInvalidado')).toMatchObject([{ origen: 'comandante', plan_id: 2 }]);
    const anterior = { ...a.estado.unidades.get('AMB-01') }; const n = a.mensajes.length;
    s.recibir(paqueteCapturado(medico, 6, 'avanzar'));
    expect(a.mensajes.slice(n).filter((m) => m.ev === 'UnidadEn')).toEqual([]);
    expect(a.estado.unidades.get('AMB-01')).toEqual(anterior);
    expect(ordenes(a)).toHaveLength(1); expect(htmlPlan(a)).toContain('invalidado');
    expect(htmlPlan(a)).toContain('data-dec="aprobar" data-plan="3"');
  });

  it('reinicio real crea otra época y no admite el paquete viejo ni el Sí atrasado', () => {
    const { a, s } = reproducir(medico, [0, 1, 3, 4, 5, 6]);
    const viejo = a.sesionId; s.comenzar(); s.instalar(snapshotCapturado(medico, 7));
    expect(a.sesionId).not.toBe(viejo); expect(a.revision).toBe(0);
    expect(s.recibir(paqueteCapturado(medico, 3))).toBe(false);
    expect(ordenes(a)).toEqual([]); expect(mover(a)).toEqual([]);
    expect(respuestaCapturada(medico, 8, 'aprobar')).toMatchObject({ error: expect.stringContaining('sesión antigua') });
    expect(respuestaCapturada(medico, 9, 'cerrar')).toMatchObject({ cerrada: true, mensajes: a.mensajes.length });
  });

  it('pinta las alertas de E3/E10 capturadas y retira el cierre al reabrir E3', () => {
    const { a, s } = reproducir(alertas, [0, 1, 2, 3]);
    expect(a.mensajes.filter((m) => m.ev === 'CalleCerrada')).toMatchObject([{ origen: 'infraestructura', arista: 0 }]);
    expect(a.estado.cierres.get(0)?.confirmado).toBe(true); expect(htmlRegistro(a)).toContain('CalleCerrada');
    s.recibir(paqueteCapturado(alertas, 4, 'avanzar'));
    expect(a.mensajes.filter((m) => m.ev === 'ReporteDeCampo')).toMatchObject([{ origen: 'enlace-de-campo', unidad: 'AMB-01' }]);
    expect(htmlDeAlertas(a.estado)).toContain('DUDOSO');
    expect(htmlDeAlertas(a.estado)).toContain('sin modelo conectado');
    s.recibir(paqueteCapturado(alertas, 5, 'avanzar'));
    expect(a.mensajes.filter((m) => m.ev === 'UnidadSinSenal')).toMatchObject([{ origen: 'enlace-de-campo', unidad: 'AMB-01' }]);
    expect(a.estado.unidades.get('AMB-01')?.sin_senal).toBe(true);
    expect(htmlDeAlertas(a.estado)).toContain('AMB-01'); expect(htmlDeAlertas(a.estado)).toContain('sin señal');
    s.recibir(paqueteCapturado(alertas, 6, 'avanzar'));
    expect(a.mensajes.filter((m) => m.ev === 'CalleReabierta')).toMatchObject([{ origen: 'infraestructura', arista: 0 }]);
    expect(a.estado.cierres.has(0)).toBe(false); expect(htmlRegistro(a)).toContain('CalleReabierta');
  });

  it('la primera actualización real puede adelantarse al snapshot sin duplicar su registro inicial', () => {
    const a = new Almacen(); const s = new SincronizacionViva(a);
    const p = paqueteCapturado(medico, 0); s.recibir(p); s.instalar(medico.inicial); s.recibir(p);
    expect(a.mensajes).toEqual([...medico.inicial.emitidos, ...p.mensajes]);
    expect(a.mensajes).toHaveLength(p.desde + p.mensajes.length);
    expect(a.estado.planes.get(1)?.estado).toBe('propuesto');
  });
});
