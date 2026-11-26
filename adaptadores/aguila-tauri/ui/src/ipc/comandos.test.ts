import { beforeEach, describe, expect, it, vi } from 'vitest';
const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));
import { comandos, escucharActualizacion, escucharError } from './comandos';

beforeEach(() => { mocks.invoke.mockReset(); mocks.listen.mockReset(); });

describe('contrato IPC de sesión viva', () => {
  it('aprobar/rechazar/invalidar llevan la época, plan y motivo sin publicar eventos desde UI', async () => {
    await comandos.aprobarPlan(7, 'epoca-1');
    await comandos.rechazarPlan(8, 'otra ruta', 'epoca-1');
    await comandos.invalidarPlan(9, 'vía cortada', 'epoca-1');
    expect(mocks.invoke.mock.calls).toEqual([
      ['aprobar_plan', { planId: 7, sesionId: 'epoca-1' }],
      ['rechazar_plan', { planId: 8, motivo: 'otra ruta', sesionId: 'epoca-1' }],
      ['invalidar_plan', { planId: 9, motivo: 'vía cortada', sesionId: 'epoca-1' }],
    ]);
  });

  it('reloj y reinicio también quedan ligados a la sesión vigente', async () => {
    await comandos.iniciar('epoca-1'); await comandos.pausar('epoca-1');
    await comandos.avanzar(5, 'epoca-1'); await comandos.fijarVelocidad(10, 'epoca-1'); await comandos.reiniciar('epoca-1');
    expect(mocks.invoke.mock.calls).toEqual([
      ['iniciar', { sesionId: 'epoca-1' }], ['pausar', { sesionId: 'epoca-1' }],
      ['avanzar', { dt: 5, sesionId: 'epoca-1' }], ['fijar_velocidad', { velocidad: 10, sesionId: 'epoca-1' }],
      ['reiniciar', { sesionId: 'epoca-1' }],
    ]);
  });

  it('recuperar sólo lee la instantánea; no reproduce aprobaciones antiguas', async () => {
    await comandos.sesionActual();
    expect(mocks.invoke.mock.calls).toEqual([['sesion_actual']]);
  });

  it('escucha paquetes atómicos y errores con época por sus canales específicos', async () => {
    const recibir = vi.fn(); const error = vi.fn();
    await escucharActualizacion(recibir); await escucharError(error);
    expect(mocks.listen.mock.calls[0][0]).toBe('aguila://actualizacion');
    expect(mocks.listen.mock.calls[1][0]).toBe('aguila://error');
    const paquete = { sesion_id: 'epoca-1', revision: 1, desde: 0, mensajes: [] };
    mocks.listen.mock.calls[0][1]({ payload: paquete });
    mocks.listen.mock.calls[1][1]({ payload: { sesion_id: 'epoca-1', error: 'agente caído' } });
    expect(recibir).toHaveBeenCalledExactlyOnceWith(paquete);
    expect(error).toHaveBeenCalledExactlyOnceWith({ sesion_id: 'epoca-1', error: 'agente caído' });
  });
});
