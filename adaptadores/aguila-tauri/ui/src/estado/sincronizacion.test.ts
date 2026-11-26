import { describe, expect, it } from 'vitest';
import { Almacen } from './almacen';
import { NecesitaInstantanea, SincronizacionViva } from './sincronizacion';
import type { ActualizacionViva, EstadoDeSesion, ResumenDeEscenario } from '../ipc/dto';
import type { Mensaje } from '../ipc/tipos';

const resumen = (id = 'epoca-1'): ResumenDeEscenario => ({ nombre: 'vivo', semilla: 42, tick_s: 1, duracion_s: 100,
  mensajes: 0, unidades: [], clinicas: [], nodos: {}, aristas: {}, sesion_id: id, modo: 'vivo' });
const propuesta: Mensaje = { t: 5, origen: 'despachador', ev: 'PlanPropuesto', plan_id: 1,
  asignaciones: [], flujo: 0, demanda_total: 0, deficit: [] };
const estado = (revision: number, id = 'epoca-1', emitidos: Mensaje[] = []): EstadoDeSesion => ({
  resumen: resumen(id), revision, emitidos, fallada: false,
  reloj: { t: 5, duracion_s: 100, corriendo: false, terminado: false, velocidad: 1 },
});
const paquete = (revision: number, mensajes: Mensaje[] = [], id = 'epoca-1', desde = 0): ActualizacionViva =>
  ({ sesion_id: id, revision, mensajes, desde, reloj: estado(0).reloj });

const preparar = () => { const a = new Almacen(); return { a, s: new SincronizacionViva(a) }; };

describe('sincronización entre instantáneas y eventos del shell', () => {
  it('no pierde la última propuesta autoPausa recibida antes del snapshot inicial', () => {
    const { a, s } = preparar();
    s.recibir(paquete(2, [propuesta])); // Llegó después de capturar snapshot rev1, antes de su respuesta.
    expect(a.sesionId).toBeNull();
    s.instalar(estado(1));
    expect(a.revision).toBe(2); expect(a.mensajes).toEqual([propuesta]);
    expect(a.estado.planes.get(1)?.estado).toBe('propuesto'); expect(a.reloj.corriendo).toBe(false);
    expect(s.enEspera).toBe(0);
  });

  it('el snapshot inicial y el primer paquete no duplican las posiciones de arranque', () => {
    const { a, s } = preparar();
    const iniciales = [1, 2, 3].map((n) => ({ t: 0, origen: `AMB-0${n}`, ev: 'UnidadEn',
      unidad: `AMB-0${n}`, nodo: n - 1, restante_m: 0 }) as Mensaje);
    const p = paquete(1, [propuesta], 'epoca-1', iniciales.length);
    s.recibir(p); s.instalar(estado(0, 'epoca-1', iniciales));
    s.recibir(p);
    expect(a.mensajes).toHaveLength(4);
    expect(a.mensajes.filter((m) => m.ev === 'UnidadEn')).toHaveLength(3);
    expect(a.mensajes.filter((m) => m.ev === 'PlanPropuesto')).toHaveLength(1);
  });

  it('un snapshot viejo de igual época nunca borra un tramo ya confirmado', () => {
    const { a, s } = preparar(); s.instalar(estado(1));
    s.recibir(paquete(2, [propuesta])); s.comenzar();
    s.instalar(estado(1));
    expect(a.revision).toBe(2); expect(a.mensajes).toEqual([propuesta]);
  });

  it('durante recuperación no duplica recibo/evento y conserva la propuesta terminal', () => {
    const { a, s } = preparar(); s.instalar(estado(1));
    s.comenzar(); const p = paquete(2, [propuesta]);
    s.recibir(p); s.recibir(p); s.instalar(estado(1));
    expect(a.revision).toBe(2); expect(a.mensajes).toHaveLength(1);
    expect(s.recibir(p)).toBe(false); expect(a.mensajes).toHaveLength(1);
  });

  it('cargar/reiniciar deja fuera los paquetes de la época anterior', () => {
    const { a, s } = preparar(); s.instalar(estado(1)); s.comenzar();
    s.recibir(paquete(2, [propuesta])); s.recibir(paquete(1, [propuesta], 'epoca-2'));
    s.instalar(estado(0, 'epoca-2'));
    expect(a.exigirSesionViva()).toBe('epoca-2'); expect(a.mensajes).toEqual([propuesta]);
    expect(s.recibir(paquete(3, [propuesta]))).toBe(false); expect(a.revision).toBe(1);
  });

  it('el buffer es acotado y exige snapshot posterior al tramo descartado', () => {
    const { a, s } = preparar();
    for (let i = 1; i <= 130; i++) s.recibir(paquete(i));
    expect(s.enEspera).toBe(SincronizacionViva.MAX_PAQUETES);
    expect(() => s.instalar(estado(0))).toThrow(NecesitaInstantanea);
    expect(a.sesionId).toBeNull(); // No se publica una instantánea que sabe incompleta.
    s.instalar(estado(130)); expect(a.revision).toBe(130); expect(s.enEspera).toBe(0);
  });

  it('un error posterior a la consulta exige relectura y conserva el fallo duro', () => {
    const { a, s } = preparar(); s.instalar(estado(1)); s.comenzar();
    const marca = s.marcaLectura(); s.notificarError('epoca-1');
    expect(() => s.instalar(estado(1), marca)).toThrow(NecesitaInstantanea);
    s.instalar({ ...estado(1), fallada: true }, s.marcaLectura());
    expect(a.fallada).toBe(true); expect(a.viva).toBe(false);
    expect(a.exigirSesionParaReinicio()).toBe('epoca-1');
    expect(() => a.exigirSesionViva()).toThrow();
  });

  it('una pérdida de cursor no deja visible sólo la mitad de un reemplazo', () => {
    const { a, s } = preparar(); s.instalar(estado(1)); s.comenzar();
    s.recibir(paquete(3, [propuesta], 'epoca-1', 4));
    expect(() => s.instalar(estado(2))).toThrow(NecesitaInstantanea);
    expect(a.revision).toBe(1); expect(a.mensajes).toEqual([]);
  });
});
