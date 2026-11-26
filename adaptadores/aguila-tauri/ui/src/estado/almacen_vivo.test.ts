import { describe, expect, it } from 'vitest';
import { Almacen } from './almacen';
import type { ActualizacionViva, ResumenDeEscenario, Reloj } from '../ipc/dto';
import type { Mensaje } from '../ipc/tipos';

const reloj = (t = 0, corriendo = false): Reloj => ({ t, corriendo, duracion_s: 100, velocidad: 1, terminado: false });
const resumen = (id = 'epoca-1'): ResumenDeEscenario => ({ nombre: 'vivo', semilla: 42, tick_s: 1, duracion_s: 100,
  mensajes: 0, unidades: [], clinicas: [], nodos: {}, aristas: {}, sesion_id: id, modo: 'vivo' });
const mensaje = (ev: string, extra: object = {}) => ({ t: 1, origen: 'agente-real', ev, ...extra }) as Mensaje;
const paquete = (revision: number, desde: number, mensajes: Mensaje[], t = 1): ActualizacionViva =>
  ({ sesion_id: 'epoca-1', revision, desde, mensajes, reloj: reloj(t) });
const almacen = () => { const a = new Almacen(); a.nuevaSesion(resumen(), [], reloj(), 0); return a; };

describe('registro vivo por época, cursor y revisión', () => {
  it('el recibo y el evento idénticos sólo agregan una decisión', () => {
    const a = almacen();
    const p = paquete(1, 0, [mensaje('PlanAprobado', { plan_id: 1 })]);
    expect(a.aplicarActualizacion(p)).toBe(true);
    expect(a.aplicarActualizacion(p)).toBe(false);
    expect(a.mensajes).toHaveLength(1);
    expect(a.revision).toBe(1);
  });

  it('reiniciar cambia época: un recibo atrasado no repuebla el registro', () => {
    const a = almacen();
    a.aplicarActualizacion(paquete(1, 0, [mensaje('PlanAprobado', { plan_id: 1 })]));
    a.nuevaSesion(resumen('epoca-2'), [], reloj(), 0);
    expect(a.aplicarActualizacion(paquete(2, 1, [mensaje('UnidadAsignada', { unidad: 'BOM-01', incidente: 'I', plan_id: 1 })]))).toBe(false);
    expect(a.mensajes).toEqual([]);
    expect(a.exigirSesionViva()).toBe('epoca-2');
  });

  it('un recibo viejo sin mensajes no deshace una pausa confirmada', () => {
    const a = almacen();
    const inicio = { ...paquete(1, 0, [], 0), reloj: reloj(0, true) };
    const pausa = { ...paquete(2, 0, [], 0), reloj: reloj(0, false) };
    a.aplicarActualizacion(pausa);
    expect(a.aplicarActualizacion(inicio)).toBe(false);
    expect(a.reloj.corriendo).toBe(false);
    expect(a.revision).toBe(2);
  });

  it('rechaza huecos, solapamientos distintos y una revisión reutilizada con otro dato', () => {
    const a = almacen(); const m = mensaje('UnidadEn', { unidad: 'BOM-01', nodo: 1, restante_m: 50 });
    a.aplicarActualizacion(paquete(1, 0, [m]));
    expect(() => a.aplicarActualizacion(paquete(2, 3, [m]))).toThrow('Falta un tramo');
    expect(() => a.aplicarActualizacion(paquete(2, 0, [{ ...m, t: 2 }]))).toThrow('no coincide');
    expect(() => a.aplicarActualizacion(paquete(1, 0, []))).toThrow('datos distintos');
    expect(a.mensajes).toEqual([m]);
    expect(a.revision).toBe(1);
  });

  it('la instantánea recupera cursor y revisión sin enviar una decisión', () => {
    const a = almacen(); const m = mensaje('UnidadEn', { unidad: 'BOM-01', nodo: 1, restante_m: 50 });
    a.marcarError(); expect(a.viva).toBe(false);
    a.nuevaSesion(resumen(), [m], reloj(10), 5);
    expect(a.viva).toBe(true);
    expect(a.aplicarActualizacion(paquete(4, 0, [], 0))).toBe(false);
    expect(a.mensajes).toEqual([m]);
  });

  it('un fixture o replay sin época no puede mandar comandos; transición bloquea el vivo', () => {
    const a = almacen(); a.fijarTransicion(true);
    expect(() => a.exigirSesionViva()).toThrow('sesión viva');
    a.fijarTransicion(false); expect(a.exigirSesionViva()).toBe('epoca-1');
    const { sesion_id: _id, modo: _modo, ...historico } = resumen();
    a.nuevaSesion(historico); expect(a.viva).toBe(false);
    expect(() => a.exigirSesionViva()).toThrow('sesión viva');
  });

  it('rechaza metadatos inválidos sin alterar el registro confirmado', () => {
    const a = almacen(); const p = paquete(1, 0, []);
    expect(() => a.aplicarActualizacion({ ...p, revision: NaN })).toThrow('Revisión');
    expect(() => a.aplicarActualizacion({ ...p, reloj: { ...p.reloj, velocidad: 0 } })).toThrow('reloj');
    expect(a.revision).toBe(0); expect(a.mensajes).toEqual([]);
    a.nuevaSesion({ ...resumen(), sesion_id: '' }); expect(a.viva).toBe(false);
  });

  it('posición, cierre, señal y reporte dudoso se derivan de mensajes, no del botón', () => {
    const a = almacen();
    const eventos = [mensaje('UnidadEn', { unidad: 'BOM-01', nodo: 6, restante_m: 12 }),
      mensaje('CalleCerrada', { arista: 2, motivo: 'obra', emisor: 'MML', latencia_s: 0, confiabilidad: 1 }),
      mensaje('UnidadSinSenal', { unidad: 'BOM-01', ultimo_nodo: 6, silencio_s: 40 }),
      mensaje('ReporteDeCampo', { unidad: 'BOM-01', categoria: 'Otro', nodo: 6, detalle: 'DUDOSO: humo', confianza: 0.2 })];
    a.aplicarActualizacion(paquete(1, 0, eventos));
    expect(a.estado.unidades.get('BOM-01')).toMatchObject({ nodo: 6, restante_m: 12, sin_senal: true });
    expect(a.estado.cierres.get(2)?.confirmado).toBe(true);
    expect(a.estado.reportes_de_campo[0].detalle).toBe('DUDOSO: humo');
    expect(a.estado.planes.size).toBe(0);
  });
});
