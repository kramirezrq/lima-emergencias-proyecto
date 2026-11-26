// Registro de eventos: el estado de la pantalla se deriva de aquí.
import type { Mensaje, NombreEvento } from '../ipc/tipos';
import { PREFIJO_DUDOSO, esDudoso } from '../estado/alertas';
import { esc, mmss } from './formato';

export type Familia = 'pl' | 'in' | 'ca' | 'cm' | 'un' | 'otros';

export const FAMILIA: Record<NombreEvento, Familia> = {
  PlanPropuesto: 'pl', PlanAprobado: 'pl', PlanRechazado: 'pl', PlanInvalidado: 'pl', Deficit: 'pl',
  UnidadAsignada: 'un', UnidadEn: 'un', UnidadAveriada: 'un', PatrullaAsignada: 'un',
  OrdenCierre: 'ca', CalleCerrada: 'ca', CalleReabierta: 'ca',
  CamasDisponibles: 'cm', CamaReservada: 'cm', ReservaSolicitud: 'cm', Derivacion: 'cm',
  IncidenteReportado: 'in', PrioridadIncidente: 'in', LlamadaDescartada: 'in', NotificarPNP: 'in',
  Cobertura: 'otros', SolicitudCruce: 'otros', CruceAcordado: 'otros',
  MensajeRadio: 'un', ReporteDeCampo: 'un', UnidadSinSenal: 'un', SenalRecuperada: 'un', OrdenConfirmada: 'un', OrdenSinRespuesta: 'un',
};

export function resumen(m: Mensaje): string {
  switch (m.ev) {
    case 'IncidenteReportado': return `${m.id} · ${m.tipo} · gravedad ${m.gravedad}${m.codigo_incendio ? ` · código ${m.codigo_incendio}` : ''}`;
    case 'PrioridadIncidente': return `${m.id} · orden ${m.orden} · base ${m.prioridad_base}`;
    case 'LlamadaDescartada': return m.motivo;
    case 'PlanPropuesto': return `plan ${m.plan_id} · flujo ${m.flujo} de ${m.demanda_total}${m.deficit?.length ? ` · falta ${m.deficit.map((d) => `${d.faltan} ${d.tipo}`).join(', ')}` : ''}`;
    case 'PlanAprobado': return `plan ${m.plan_id} aprobado por el Comandante`;
    case 'PlanRechazado': return `plan ${m.plan_id} rechazado: ${m.motivo}`;
    case 'PlanInvalidado': return `plan ${m.plan_id} invalidado: ${m.motivo}`;
    case 'Deficit': return `${m.incidente} · ${m.tipo} · pedidas ${m.pedidas}, asignadas ${m.asignadas}`;
    case 'UnidadAsignada': return `${m.unidad} → ${m.incidente}${m.tipo_ambulancia ? ` · ambulancia ${m.tipo_ambulancia}` : ''}${m.destino ? ` → ${m.destino}` : ''}`;
    case 'UnidadEn': return `${m.unidad} · nodo ${m.nodo} · faltan ${(m.restante_m / 1000).toFixed(1)} km`;
    case 'UnidadAveriada': return `${m.unidad} · ${m.causa}`;
    case 'PatrullaAsignada': return `${m.unidad} → ${m.incidente}`;
    case 'OrdenCierre': return `arista ${m.arista} · ${m.emisor} · ${m.motivo}`;
    case 'CalleCerrada': return `arista ${m.arista} · latencia ${m.latencia_s} s · confiabilidad ${m.confiabilidad}`;
    case 'CalleReabierta': return `arista ${m.arista}`;
    case 'CamasDisponibles': return `${m.clinica} · UCI ${m.libres.UCI} · EMERG ${m.libres.EMERG} · GEN ${m.libres.GEN}`;
    case 'ReservaSolicitud': return `${m.unidad} pide ${m.especialidad} para ${m.incidente}${m.riesgo_vital ? ' · riesgo vital' : ''}`;
    case 'CamaReservada': return `${m.clinica} reserva ${m.cama} para ${m.incidente}`;
    case 'Derivacion': return `${m.de} → ${m.a} · ${m.motivo}`;
    case 'NotificarPNP': return `${m.incidente} · ${m.motivo}`;
    case 'Cobertura': return `${m.zonas_cubiertas} zonas cubiertas · tmax ${m.tmax_s} s`;
    case 'SolicitudCruce': return `${m.unidad} · ${m.de} → ${m.a}${m.urgencia ? ' · urgencia' : ''}`;
    case 'CruceAcordado': return `${m.unidad} · ${m.de} → ${m.a} · término ${m.termino}`;
    case 'MensajeRadio': return `${m.unidad} · «${m.texto}»`;
    case 'ReporteDeCampo': return `${m.unidad} · ${m.categoria}${m.nodo != null ? ` · nodo ${m.nodo}` : ''} · ${m.detalle.replace(PREFIJO_DUDOSO, '').trim()} · confianza ${m.confianza.toFixed(2)}`;
    case 'UnidadSinSenal': return `${m.unidad} · sin señal hace ${m.silencio_s} s · último nodo ${m.ultimo_nodo}`;
    case 'SenalRecuperada': return `${m.unidad} · señal recuperada en el nodo ${m.nodo}`;
    case 'OrdenConfirmada': return `${m.unidad} acusó recibo de ${m.incidente}${m.intentos > 1 ? ` · intento ${m.intentos}` : ''}`;
    case 'OrdenSinRespuesta': return `${m.unidad} sin acuse para ${m.incidente} tras ${m.intentos} intentos`;
  }
}

/** Etiqueta «DUDOSO» para los reportes de campo que E10 marcó con baja confianza. */
export const marcaDudoso = (m: Mensaje): string =>
  m.ev === 'ReporteDeCampo' && esDudoso(m.detalle) ? '<span class="tag warn">DUDOSO</span> ' : '';

export interface FiltroDeRegistro { familia: Familia | 'todos'; verUnidadEn: boolean; verJson: boolean }

export function pintarRegistro(el: HTMLElement, mensajes: readonly Mensaje[], f: FiltroDeRegistro): void {
  const visibles = mensajes
    .map((m, i) => [m, i] as const)
    .filter(([m]) => (f.verUnidadEn || m.ev !== 'UnidadEn') && (f.familia === 'todos' || FAMILIA[m.ev] === f.familia))
    .sort((a, b) => b[0].t - a[0].t || b[1] - a[1])
    .slice(0, 200);
  el.innerHTML = visibles.map(([m]) => `<div class="ev ${FAMILIA[m.ev]}"><span class="t">${mmss(m.t)}</span><span class="n">${m.ev}</span>
    <span class="m">${marcaDudoso(m)}${esc(resumen(m))} <small>· ${esc(m.origen)}</small></span>${f.verJson ? `<code>${esc(JSON.stringify(m))}</code>` : ''}</div>`).join('')
    || '<p class="vacio" style="padding:10px">Aún no hay eventos. Pulsa ▶ Iniciar.</p>';
}
