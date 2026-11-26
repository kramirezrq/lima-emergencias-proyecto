// Estado de la pantalla derivado de los mensajes: función pura de Mensaje[] a Estado.
// Portado del `derivar()` de docs/ux/aguila-ux.html. La interfaz no decide: solo resume eventos.
import type { CategoriaRadio, Emisor, Faltante, Libres, Mensaje, Plan, Triaje, Tipo, TipoAmbulancia, TipoUnidad } from '../ipc/tipos';

export type EstadoDePlan = 'propuesto' | 'aprobado' | 'rechazado' | 'invalidado';

export interface IncidenteVista {
  id: string; tipo: Tipo; nodo: number; distrito: string; gravedad: number; nivel_emergencia: number;
  codigo_incendio: number | null; triaje: Triaje | null; heridos: number;
  t_reporte: number; orden: number | null; prioridad: number | null; prioridad_base: number | null;
  /** Instante de la primera `UnidadAsignada`. */
  t_asignacion: number | null; notificado_pnp: string | null;
}
export interface PlanVista extends Plan { estado: EstadoDePlan; t_propuesto: number; t_decision: number | null; motivo: string | null }
export interface UnidadVista {
  incidente: string | null; plan_id: number | null; destino: string | null; tipo_ambulancia: TipoAmbulancia | null;
  nodo: number | null; restante_m: number | null; t_posicion: number | null; averiada: string | null;
  /** E10: `UnidadSinSenal` hasta la siguiente `SenalRecuperada`. */
  sin_senal: boolean;
}
export interface CierreVista { arista: number; motivo: string; emisor: Emisor; t: number; confirmado: boolean }
export interface DeficitVista extends Faltante { pedidas: number; asignadas: number; tipo: TipoUnidad }

export interface Estado {
  t: number;
  incidentes: Map<string, IncidenteVista>;
  llamadas_descartadas: { t: number; motivo: string }[];
  planes: Map<number, PlanVista>;
  unidades: Map<string, UnidadVista>;
  camas: Map<string, Libres>;
  cierres: Map<number, CierreVista>;
  reservas: { t: number; clinica: string; cama: string; incidente: string }[];
  solicitudes_de_cama: { t: number; unidad: string; incidente: string; especialidad: string }[];
  derivaciones: { t: number; de: string; a: string; motivo: string }[];
  deficits: DeficitVista[];
  /** E10: mensajes de radio ya clasificados, en orden de llegada. */
  reportes_de_campo: { t: number; unidad: string; categoria: CategoriaRadio; nodo: number | null; detalle: string; confianza: number }[];
  /** Tiempo de respuesta: primera `UnidadAsignada` menos `IncidenteReportado` (métrica del Hito 0). */
  respuesta: Map<string, number>;
}

const unidadVacia = (): UnidadVista => ({
  incidente: null, plan_id: null, destino: null, tipo_ambulancia: null, nodo: null, restante_m: null, t_posicion: null, averiada: null, sin_senal: false,
});

/** Orden estable por `t`; a igual `t` se respeta el orden de llegada, como en el registro del simulador. */
export function ordenar(mensajes: readonly Mensaje[]): Mensaje[] {
  return mensajes.map((m, i) => [m, i] as const).sort((a, b) => a[0].t - b[0].t || a[1] - b[1]).map(([m]) => m);
}

export function derivar(mensajes: readonly Mensaje[], unidades: readonly string[] = []): Estado {
  const s: Estado = {
    t: 0, incidentes: new Map(), llamadas_descartadas: [], planes: new Map(), unidades: new Map(), camas: new Map(),
    cierres: new Map(), reservas: [], solicitudes_de_cama: [], derivaciones: [], deficits: [], reportes_de_campo: [], respuesta: new Map(),
  };
  for (const id of unidades) s.unidades.set(id, unidadVacia());
  for (const m of ordenar(mensajes)) {
    s.t = Math.max(s.t, m.t);
    aplicar(s, m);
  }
  return s;
}

function unidad(s: Estado, id: string): UnidadVista {
  let u = s.unidades.get(id);
  if (!u) { u = unidadVacia(); s.unidades.set(id, u); }
  return u;
}

function decidir(s: Estado, id: number, estado: EstadoDePlan, t: number, motivo: string | null): void {
  const p = s.planes.get(id);
  if (p) Object.assign(p, { estado, t_decision: t, motivo });
}

function aplicar(s: Estado, m: Mensaje): void {
  switch (m.ev) {
    case 'IncidenteReportado':
      s.incidentes.set(m.id, {
        id: m.id, tipo: m.tipo, nodo: m.nodo, distrito: m.distrito, gravedad: m.gravedad, nivel_emergencia: m.nivel_emergencia,
        codigo_incendio: m.codigo_incendio ?? null, triaje: m.triaje ?? null, heridos: m.heridos ?? 0,
        t_reporte: m.t, orden: null, prioridad: null, prioridad_base: null, t_asignacion: null, notificado_pnp: null,
      });
      break;
    case 'PrioridadIncidente': {
      const i = s.incidentes.get(m.id);
      if (i) Object.assign(i, { orden: m.orden, prioridad: m.prioridad, prioridad_base: m.prioridad_base });
      break;
    }
    case 'LlamadaDescartada': s.llamadas_descartadas.push({ t: m.t, motivo: m.motivo }); break;
    case 'PlanPropuesto': {
      const { ev: _ev, t: _t, origen: _o, ...plan } = m;
      s.planes.set(m.plan_id, { ...plan, deficit: plan.deficit ?? [], estado: 'propuesto', t_propuesto: m.t, t_decision: null, motivo: null });
      break;
    }
    case 'PlanAprobado': decidir(s, m.plan_id, 'aprobado', m.t, null); break;
    case 'PlanRechazado': decidir(s, m.plan_id, 'rechazado', m.t, m.motivo); break;
    case 'PlanInvalidado': decidir(s, m.plan_id, 'invalidado', m.t, m.motivo); break;
    case 'UnidadAsignada': {
      Object.assign(unidad(s, m.unidad), {
        incidente: m.incidente, plan_id: m.plan_id ?? null, destino: m.destino ?? null, tipo_ambulancia: m.tipo_ambulancia ?? null,
      });
      const i = s.incidentes.get(m.incidente);
      if (i && i.t_asignacion === null) { i.t_asignacion = m.t; s.respuesta.set(i.id, m.t - i.t_reporte); }
      break;
    }
    case 'UnidadEn': Object.assign(unidad(s, m.unidad), { nodo: m.nodo, restante_m: m.restante_m, t_posicion: m.t }); break;
    case 'UnidadAveriada': unidad(s, m.unidad).averiada = m.causa; break;
    case 'OrdenCierre':
      if (!s.cierres.has(m.arista)) s.cierres.set(m.arista, { arista: m.arista, motivo: m.motivo, emisor: m.emisor, t: m.t, confirmado: false });
      break;
    case 'CalleCerrada': s.cierres.set(m.arista, { arista: m.arista, motivo: m.motivo, emisor: m.emisor, t: m.t, confirmado: true }); break;
    case 'CalleReabierta': s.cierres.delete(m.arista); break;
    case 'CamasDisponibles': s.camas.set(m.clinica, { ...m.libres }); break;
    case 'ReservaSolicitud': s.solicitudes_de_cama.push({ t: m.t, unidad: m.unidad, incidente: m.incidente, especialidad: m.especialidad }); break;
    case 'CamaReservada': s.reservas.push({ t: m.t, clinica: m.clinica, cama: m.cama, incidente: m.incidente }); break;
    case 'Derivacion': s.derivaciones.push({ t: m.t, de: m.de, a: m.a, motivo: m.motivo }); break;
    case 'Deficit':
      s.deficits.push({ incidente: m.incidente, tipo: m.tipo, pedidas: m.pedidas, asignadas: m.asignadas, faltan: m.faltan });
      break;
    case 'NotificarPNP': {
      const i = s.incidentes.get(m.incidente);
      if (i) i.notificado_pnp = m.motivo;
      break;
    }
    case 'PatrullaAsignada': unidad(s, m.unidad).incidente = m.incidente; break;
    case 'UnidadSinSenal': unidad(s, m.unidad).sin_senal = true; break;
    case 'SenalRecuperada': Object.assign(unidad(s, m.unidad), { sin_senal: false, nodo: m.nodo, t_posicion: m.t }); break;
    case 'ReporteDeCampo': s.reportes_de_campo.push({ t: m.t, unidad: m.unidad, categoria: m.categoria, nodo: m.nodo ?? null, detalle: m.detalle, confianza: m.confianza }); break;
    case 'MensajeRadio': case 'OrdenConfirmada': case 'OrdenSinRespuesta': break;
    case 'Cobertura': case 'SolicitudCruce': case 'CruceAcordado': break;
    default: { const _exhaustivo: never = m; return _exhaustivo; }
  }
}

/** Incidentes en orden de atención (`PrioridadIncidente.orden`); sin orden, al final y por llegada. */
export function incidentesEnOrden(s: Estado): IncidenteVista[] {
  return [...s.incidentes.values()].sort((a, b) => (a.orden ?? Infinity) - (b.orden ?? Infinity) || a.t_reporte - b.t_reporte);
}

/** El último plan que espera decisión, si hay. */
export function planPendiente(s: Estado): PlanVista | undefined {
  return [...s.planes.values()].filter((p) => p.estado === 'propuesto').pop();
}
