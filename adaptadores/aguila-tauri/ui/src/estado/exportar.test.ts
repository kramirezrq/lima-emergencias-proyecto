import { describe, expect, it } from 'vitest';
import { Almacen } from './almacen';
import { prepararRegistro } from './exportar';
import type { Mensaje } from '../ipc/tipos';
import type { ResumenDeEscenario } from '../ipc/dto';

const resumen = (id = 'epoca-1'): ResumenDeEscenario => ({ nombre: 'aguila_aprobacion_humana', semilla: 42,
  tick_s: 1, duracion_s: 240, mensajes: 0, unidades: [], clinicas: [], nodos: {}, aristas: {}, sesion_id: id, modo: 'vivo' });
const mensaje = { ev: 'PlanAprobado', t: 5, origen: 'comandante', plan_id: 1 } as Mensaje;

describe('registro descargable de la misma sesión', () => {
  it('serializa época, revisión, reloj y mensajes sin publicar ni repetir decisiones', () => {
    const a = new Almacen(); a.nuevaSesion(resumen(), [mensaje], undefined, 7);
    const antes = [...a.mensajes]; const r = prepararRegistro(a, '2026-11-22T12:00:00Z');
    expect(r.nombre).toBe('aguila-epoca-1-r7.json');
    expect(JSON.parse(r.json)).toMatchObject({ esquema: 'aguila-registro-vivo-v1', sesion_id: 'epoca-1',
      revision: 7, resumen: { nombre: 'aguila_aprobacion_humana' }, reloj: a.reloj,
      exportado_en: '2026-11-22T12:00:00Z', mensajes: antes, vista_sincronizada: true });
    expect(a.mensajes).toEqual(antes); expect(a.revision).toBe(7);
    a.recibir({ ...mensaje, t: 6 }); expect(JSON.parse(r.json).mensajes).toHaveLength(1);
  });

  it('el nombre es un archivo JSON simple, no una ruta ni una URL elegida por el mensaje', () => {
    const a = new Almacen(); a.nuevaSesion(resumen('../otro:/archivo'), [], undefined, 1, true);
    const r = prepararRegistro(a);
    expect(r.nombre).not.toMatch(/[/:]/); expect(r.nombre.endsWith('.json')).toBe(true);
    expect(JSON.parse(r.json)).toMatchObject({ fallada: true, vista_sincronizada: true });
  });

  it('sin sesión o con un reemplazo en curso no mezcla registros en una descarga', () => {
    const a = new Almacen(); expect(() => prepararRegistro(a)).toThrow('No hay una sesión');
    a.nuevaSesion(resumen()); a.fijarTransicion(true);
    expect(() => prepararRegistro(a)).toThrow('cambio de sesión');
  });
});
