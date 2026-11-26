// Envoltorios tipados de los comandos Tauri (adaptadores/aguila-tauri/src/comandos.rs).
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  ActualizacionViva, CapasDelMapa, ComparacionDeOrden, Doctrina, ErrorDeSesion, EstadoDeSesion, FichaDeEscenario, MetricasDeRespuesta, Reloj,
  ValidacionDelMapa,
} from './dto';
import type { Mensaje } from './tipos';

export const EVENTO_MENSAJE = 'aguila://mensaje';
export const EVENTO_RELOJ = 'aguila://reloj';
export const EVENTO_ACTUALIZACION = 'aguila://actualizacion';

export const comandos = {
  listarEscenarios: () => invoke<FichaDeEscenario[]>('listar_escenarios'),
  cargarEscenario: (nombre: string) => invoke<EstadoDeSesion>('cargar_escenario', { nombre }),
  sesionActual: () => invoke<EstadoDeSesion | null>('sesion_actual'),
  iniciar: (sesionId: string) => invoke<ActualizacionViva>('iniciar', { sesionId }),
  pausar: (sesionId: string) => invoke<ActualizacionViva>('pausar', { sesionId }),
  avanzar: (dt: number, sesionId: string) => invoke<ActualizacionViva>('avanzar', { dt, sesionId }),
  reiniciar: (sesionId: string) => invoke<EstadoDeSesion>('reiniciar', { sesionId }),
  fijarVelocidad: (velocidad: number, sesionId: string) => invoke<ActualizacionViva>('fijar_velocidad', { velocidad, sesionId }),
  aprobarPlan: (planId: number, sesionId: string) => invoke<ActualizacionViva>('aprobar_plan', { planId, sesionId }),
  rechazarPlan: (planId: number, motivo: string, sesionId: string) => invoke<ActualizacionViva>('rechazar_plan', { planId, motivo, sesionId }),
  invalidarPlan: (planId: number, motivo: string, sesionId: string) => invoke<ActualizacionViva>('invalidar_plan', { planId, motivo, sesionId }),
  obtenerMapa: () => invoke<CapasDelMapa>('obtener_mapa'),
  obtenerDoctrina: () => invoke<Doctrina>('obtener_doctrina'),
  validarMapa: () => invoke<ValidacionDelMapa>('validar_mapa'),
  metricas: () => invoke<MetricasDeRespuesta>('metricas'),
  compararOrden: (escenario: string, unidades: number, servicioS: number) =>
    invoke<ComparacionDeOrden>('comparar_orden', { escenario, unidades, servicioS }),
};

export const escucharMensajes = (f: (m: Mensaje) => void): Promise<UnlistenFn> =>
  listen<Mensaje>(EVENTO_MENSAJE, (e) => f(e.payload));

export const escucharReloj = (f: (r: Reloj) => void): Promise<UnlistenFn> =>
  listen<Reloj>(EVENTO_RELOJ, (e) => f(e.payload));

export const escucharActualizacion = (f: (a: ActualizacionViva) => void): Promise<UnlistenFn> =>
  listen<ActualizacionViva>(EVENTO_ACTUALIZACION, (e) => f(e.payload));

export const escucharError = (f: (a: ErrorDeSesion) => void): Promise<UnlistenFn> =>
  listen<ErrorDeSesion>('aguila://error', (e) => f(e.payload));
