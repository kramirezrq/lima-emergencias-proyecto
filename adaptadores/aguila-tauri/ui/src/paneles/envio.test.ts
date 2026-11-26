import { describe, expect, it, vi } from 'vitest';
import { EnvioDeDecision, type EnlacesDeDecision } from './envio';
import type { ActualizacionViva } from '../ipc/dto';

const recibo = (): ActualizacionViva => ({ sesion_id: 'epoca-1', revision: 1, desde: 0, mensajes: [],
  reloj: { t: 1, duracion_s: 100, corriendo: false, terminado: false, velocidad: 1 } });
const enlaces = (): EnlacesDeDecision => ({ sesionId: () => 'epoca-1', aplicar: vi.fn(), pintar: vi.fn(), avisar: vi.fn() });

describe('entrega de la decisión al ejecutor', () => {
  it('un doble clic sólo invoca una vez y mantiene pendiente hasta recibir respuesta', async () => {
    const envio = new EnvioDeDecision(); const e = enlaces(); const exito = vi.fn();
    let resolver: (a: ActualizacionViva) => void = () => { throw new Error('sin promesa'); };
    const llamada = vi.fn(() => new Promise<ActualizacionViva>((r) => { resolver = r; }));
    const primera = envio.ejecutar(llamada, e, exito);
    expect(envio.ocupada).toBe(true); expect(exito).not.toHaveBeenCalled();
    expect(await envio.ejecutar(llamada, e, exito)).toBe(false);
    expect(llamada).toHaveBeenCalledExactlyOnceWith('epoca-1');
    resolver(recibo()); expect(await primera).toBe(true);
    expect(e.aplicar).toHaveBeenCalledExactlyOnceWith(recibo());
    expect(exito).toHaveBeenCalledTimes(1); expect(envio.ocupada).toBe(false);
  });

  it('un error de envío no pinta aprobación, no cierra como éxito y no se reintenta', async () => {
    const envio = new EnvioDeDecision(); const e = enlaces(); const exito = vi.fn();
    const error = new Error('bus no disponible'); const llamada = vi.fn().mockRejectedValue(error);
    expect(await envio.ejecutar(llamada, e, exito)).toBe(false);
    expect(e.aplicar).not.toHaveBeenCalled(); expect(exito).not.toHaveBeenCalled();
    expect(e.avisar).toHaveBeenCalledExactlyOnceWith(error);
    expect(llamada).toHaveBeenCalledTimes(1); expect(envio.ocupada).toBe(false);
  });

  it('una respuesta de la sesión anterior no modifica ni cierra la nueva', async () => {
    const envio = new EnvioDeDecision(); const e = enlaces(); const exito = vi.fn(); let id = 'epoca-1';
    e.sesionId = () => id;
    let resolver: (a: ActualizacionViva) => void = () => { throw new Error('sin promesa'); };
    const pendiente = envio.ejecutar(() => new Promise<ActualizacionViva>((r) => { resolver = r; }), e, exito);
    id = 'epoca-2'; resolver(recibo()); expect(await pendiente).toBe(false);
    expect(e.aplicar).not.toHaveBeenCalled(); expect(exito).not.toHaveBeenCalled();
    expect(e.avisar).toHaveBeenCalledTimes(1);
  });

  it('sin sesión viva no envía nada, ni siquiera con un número de plan visible', async () => {
    const envio = new EnvioDeDecision(); const e = enlaces(); const llamada = vi.fn();
    e.sesionId = () => { throw new Error('sólo lectura'); };
    expect(await envio.ejecutar(llamada, e, vi.fn())).toBe(false);
    expect(llamada).not.toHaveBeenCalled(); expect(e.avisar).toHaveBeenCalledTimes(1);
  });
});
