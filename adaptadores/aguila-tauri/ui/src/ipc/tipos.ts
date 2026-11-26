// Tipos TS escritos a mano a partir de contratos/src/evento.rs y de los DTO de aguila-nucleo.
// Los fija el fixture adaptadores/aguila-nucleo/fixtures/eventos.json (ver contrato.test.ts):
// si un contrato cambia en Rust, la prueba de Rust o la de TS falla.

export type Tipo = 'incendio' | 'accidente' | 'medico' | 'fuga_gas' | 'rescate' | 'robo' | 'rina';
export type TipoUnidad = 'ambulancia' | 'bomberos' | 'policia' | 'serenazgo';
export type TipoAmbulancia = 'I' | 'II' | 'III';
export type Triaje = 'I' | 'II' | 'III' | 'IV';
export type Especialidad = 'UCI' | 'EMERG' | 'GEN';
export type Emisor = 'MML' | 'ATU' | 'PNP' | 'DISTRITO';
export type CategoriaRadio = 'Averia' | 'CalleBloqueada' | 'EnEscena' | 'Disponible' | 'Peligro' | 'Otro';
export interface Libres { UCI: number; EMERG: number; GEN: number }
export type Demanda = Partial<Record<TipoUnidad, number>>;

export interface Incidente {
  id: string; tipo: Tipo; nodo: number; distrito: string; gravedad: number; nivel_emergencia: number;
  codigo_incendio?: number | null; triaje?: Triaje | null; heridos?: number; demanda?: Demanda;
}
export interface Asignacion { unidad: string; incidente: string; tipo_ambulancia?: TipoAmbulancia | null }
export interface Faltante { incidente: string; tipo: TipoUnidad; faltan: number }
export interface Plan { plan_id: number; asignaciones: Asignacion[]; flujo: number; demanda_total: number; deficit: Faltante[] }

/** Unión discriminada por `ev`, una variante por cada `Evento` de Rust. */
export type Evento =
  | ({ ev: 'IncidenteReportado' } & Incidente)
  | { ev: 'LlamadaDescartada'; motivo: string }
  | { ev: 'OrdenCierre'; arista: number; motivo: string; duracion_s?: number | null; emisor: Emisor }
  | { ev: 'CalleCerrada'; arista: number; motivo: string; emisor: Emisor; latencia_s: number; confiabilidad: number }
  | { ev: 'CalleReabierta'; arista: number }
  | { ev: 'UnidadAsignada'; unidad: string; incidente: string; plan_id?: number | null; destino?: string | null; tipo_ambulancia?: TipoAmbulancia | null }
  | { ev: 'UnidadEn'; unidad: string; nodo: number; restante_m: number }
  | { ev: 'UnidadAveriada'; unidad: string; causa: string }
  | ({ ev: 'PlanPropuesto' } & Plan)
  | { ev: 'PlanAprobado'; plan_id: number }
  | { ev: 'PlanRechazado'; plan_id: number; motivo: string }
  | { ev: 'PlanInvalidado'; plan_id: number; motivo: string }
  | { ev: 'PrioridadIncidente'; id: string; prioridad_base: number; prioridad: number; orden: number }
  | { ev: 'Deficit'; incidente: string; tipo: TipoUnidad; pedidas: number; asignadas: number; faltan: number }
  | { ev: 'PatrullaAsignada'; unidad: string; incidente: string }
  | { ev: 'NotificarPNP'; incidente: string; motivo: string }
  | { ev: 'Cobertura'; puntos: number[]; zonas_cubiertas: number; tmax_s: number }
  | { ev: 'SolicitudCruce'; unidad: string; de: string; a: string; incidente: string; urgencia: boolean }
  | { ev: 'CruceAcordado'; unidad: string; de: string; a: string; incidente: string; termino: number }
  | { ev: 'ReservaSolicitud'; unidad: string; incidente: string; especialidad: Especialidad; riesgo_vital: boolean }
  | { ev: 'CamaReservada'; clinica: string; cama: string; incidente: string }
  | { ev: 'CamasDisponibles'; clinica: string; libres: Libres }
  | { ev: 'Derivacion'; de: string; a: string; motivo: string }
  | { ev: 'MensajeRadio'; unidad: string; texto: string }
  | { ev: 'ReporteDeCampo'; unidad: string; categoria: CategoriaRadio; nodo?: number | null; detalle: string; confianza: number }
  | { ev: 'UnidadSinSenal'; unidad: string; ultimo_nodo: number; silencio_s: number }
  | { ev: 'SenalRecuperada'; unidad: string; nodo: number }
  | { ev: 'OrdenConfirmada'; unidad: string; incidente: string; intentos: number }
  | { ev: 'OrdenSinRespuesta'; unidad: string; incidente: string; intentos: number };

export type NombreEvento = Evento['ev'];
/** Sobre de cada evento: `{t, origen, ev, …}` tal como lo serializa serde. */
export type Mensaje = Evento & { t: number; origen: string };

/** Los 29 nombres, en el orden de `contratos/src/evento.rs`. */
export const NOMBRES_EVENTO = [
  'IncidenteReportado', 'LlamadaDescartada', 'OrdenCierre', 'CalleCerrada', 'CalleReabierta', 'UnidadAsignada',
  'UnidadEn', 'UnidadAveriada', 'PlanPropuesto', 'PlanAprobado', 'PlanRechazado', 'PlanInvalidado',
  'PrioridadIncidente', 'Deficit', 'PatrullaAsignada', 'NotificarPNP', 'Cobertura', 'SolicitudCruce',
  'CruceAcordado', 'ReservaSolicitud', 'CamaReservada', 'CamasDisponibles', 'Derivacion',
  'MensajeRadio', 'ReporteDeCampo', 'UnidadSinSenal', 'SenalRecuperada', 'OrdenConfirmada', 'OrdenSinRespuesta',
] as const satisfies readonly NombreEvento[];
