// DTO de los comandos de aguila-nucleo (adaptadores/aguila-nucleo/src).
import type { Libres, Mensaje, TipoAmbulancia, TipoUnidad } from './tipos';

export type LonLat = [number, number];

export interface FichaDeEscenario {
  nombre: string; requiere: string[]; ejecutable: boolean; duracion_s: number; incidentes: number; unidades: number;
}
export interface UnidadEnMapa {
  id: string; tipo: TipoUnidad; tipo_ambulancia: TipoAmbulancia | null; distrito: string; nodo: number; lon_lat: LonLat | null;
}
export interface ClinicaEnMapa { id: string; nombre: string; libres: Libres; derivar_a: string | null; lon_lat: LonLat | null }
export interface ResumenDeEscenario {
  nombre: string; semilla: number; tick_s: number; duracion_s: number; mensajes: number;
  /** Ausentes en fixtures/replays históricos: nunca habilitan decisiones. */
  sesion_id?: string; modo?: 'vivo' | 'replay'; agentes?: string[]; decisiones_omitidas?: number;
  unidades: UnidadEnMapa[]; clinicas: ClinicaEnMapa[];
  nodos: Record<string, LonLat>;
  aristas: Record<string, [number, number]>;
}
export interface Reloj { t: number; duracion_s: number; velocidad: number; corriendo: boolean; terminado: boolean }
export interface EstadoDeSesion { resumen: ResumenDeEscenario; emitidos: Mensaje[]; reloj: Reloj; revision: number; fallada: boolean }

/** Paquete atómico del ejecutor: epoch, cursor previo y revisión monotónica. */
export interface ActualizacionViva {
  sesion_id: string; desde: number; revision: number; mensajes: Mensaje[]; reloj: Reloj;
}

export interface ColeccionGeo { type: 'FeatureCollection'; features: unknown[] }
export interface CapasDelMapa {
  calles: ColeccionGeo; zonas: ColeccionGeo; clinicas: ColeccionGeo;
  limites: [number, number, number, number]; atribucion: string;
}

export interface RutaZonaClinica {
  zona: number; distrito: string; clinica: string; nombre_clinica: string; costo_s: number | null; nodos: number;
}
export interface ValidacionDelMapa {
  valido: boolean; error: string | null; nodos: number; aristas: number; aristas_cerradas: number; rutas: RutaZonaClinica[];
}

export interface MetricasDeRespuesta {
  por_incidente: { incidente: string; respuesta_s: number }[]; media_s: number | null; incidentes_reportados: number;
}
export interface ResultadoDeOrden {
  espera_media_s: number; espera_ponderada_s: number; atenciones: { incidente: string; gravedad: number; espera_s: number }[];
}
export interface ComparacionDeOrden {
  unidades: number; servicio_s: number; incidentes: number; fifo: ResultadoDeOrden; por_gravedad: ResultadoDeOrden;
}

/** Doctrina v2 (contratos/src/doctrina.rs); solo lo que la pantalla lee con tipo. */
export interface Doctrina {
  version: number; fecha: string; supuestos: string[]; respaldo_normativo: Record<string, string>;
  tiempo_max_respuesta_s: Record<string, number>;
  incidentes: Record<string, Record<string, unknown>>;
  codigos_incendio: Record<string, Record<string, number>>;
  triaje_nts042: Record<string, { prioridad_base: number; ambulancia: TipoAmbulancia }>;
  reglas: Record<string, unknown> & { requiere_aprobacion: boolean; permitir_invalidar_plan_aprobado: boolean };
}

export interface ErrorDeSesion { sesion_id: string; error: string }
