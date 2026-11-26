// Paneles de la consola: incidentes, unidades y clínicas. Solo leen el estado derivado.
import type { ResumenDeEscenario } from '../ipc/dto';
import type { Doctrina } from '../ipc/dto';
import { incidentesEnOrden, type Estado } from '../estado/derivar';
import { COLOR_UNIDAD, esc, mmss } from './formato';

export function pintarIncidentes(el: HTMLElement, s: Estado, ahora: number, doctrina: Doctrina | null): void {
  const lista = incidentesEnOrden(s);
  if (!lista.length) { el.innerHTML = '<p class="vacio">Sin incidentes todavía.</p>'; return; }
  el.innerHTML = lista.map((i) => {
    const meta = doctrina?.tiempo_max_respuesta_s[i.tipo] ?? 600;
    const respondido = s.respuesta.get(i.id);
    const transcurrido = respondido ?? Math.max(0, ahora - i.t_reporte);
    const pct = Math.min(100, (transcurrido / meta) * 100);
    const clase = respondido != null ? '' : pct >= 100 ? 'bad' : pct >= 70 ? 'warn' : '';
    const espera = respondido != null
      ? `Despachado en <b class="mono">${mmss(respondido)}</b>`
      : `Esperando unidad <b class="mono">${mmss(transcurrido)}</b>`;
    return `<article class="inc"><h3><span class="orden" title="Orden de atención (PrioridadIncidente)">${i.orden ?? '–'}</span>
      ${esc(i.id)} · ${esc(i.tipo)}<span class="tag ${i.gravedad >= 4 ? 'bad' : 'warn'}">gravedad ${i.gravedad}</span>
      ${i.prioridad_base != null ? `<span class="tag info">prioridad base ${i.prioridad_base}</span>` : ''}</h3>
      <p>${esc(i.distrito)} · nodo ${i.nodo} · nivel ${i.nivel_emergencia}${i.codigo_incendio ? ` · código ${i.codigo_incendio}` : ''}${i.triaje ? ` · triaje ${i.triaje}` : ''} · ${i.heridos} herido(s)</p>
      ${i.notificado_pnp ? `<p class="tag warn">PNP notificada: ${esc(i.notificado_pnp)}</p>` : ''}
      <div class="fila"><span>${espera}</span><span class="mono" title="tiempo_max_respuesta_s">meta ${mmss(meta)}</span></div>
      <div class="barra-t ${clase}" role="img" aria-label="${Math.round(pct)}% de la meta de respuesta"><i style="width:${pct}%"></i></div></article>`;
  }).join('');
}

export function pintarUnidades(el: HTMLElement, s: Estado, r: ResumenDeEscenario | null, seleccion: string | null): void {
  if (!r) { el.innerHTML = '<p class="vacio">Carga un escenario.</p>'; return; }
  el.innerHTML = r.unidades.map((u) => {
    const v = s.unidades.get(u.id);
    const [texto, clase] = v?.averiada ? ['Averiada', 'bad'] : v?.sin_senal ? ['Sin señal', 'warn'] : v?.incidente ? (v.restante_m === 0 ? ['En escena', 'ok'] : ['Asignada', 'info']) : ['Libre', ''];
    let sub = `${u.tipo}${u.tipo_ambulancia ? ` · tipo ${u.tipo_ambulancia}` : ''} · ${u.distrito} · nodo ${v?.nodo ?? u.nodo}`;
    if (v?.incidente) sub += ` → ${v.incidente}${v.destino ? ` → ${v.destino}` : ''}`;
    if (v?.restante_m) sub += ` · faltan ${(v.restante_m / 1000).toFixed(1)} km`;
    if (v?.averiada) sub += ` · ${v.averiada}`;
    return `<button class="uni ${seleccion === u.id ? 'sel' : ''}" data-uni="${esc(u.id)}" aria-pressed="${seleccion === u.id}">
      <i class="pt" style="background:${COLOR_UNIDAD[u.tipo]}"></i><b class="mono">${esc(u.id)}</b>
      <span class="tag ${clase}">${texto}</span><small>${esc(sub)}</small></button>`;
  }).join('') || '<p class="vacio">El escenario no trae unidades.</p>';
}

export function pintarClinicas(el: HTMLElement, s: Estado, r: ResumenDeEscenario | null): void {
  if (!r?.clinicas.length) { el.innerHTML = '<p class="vacio">El escenario no registra clínicas.</p>'; return; }
  el.innerHTML = r.clinicas.map((c) => {
    const libres = s.camas.get(c.id) ?? c.libres;
    const fila = (k: 'UCI' | 'EMERG' | 'GEN') => {
      const total = Math.max(c.libres[k], libres[k]);
      const puntos = Array.from({ length: Math.min(total, 30) }, (_, i) => `<i class="${i < libres[k] ? '' : 'x'}"></i>`).join('');
      return `<div class="fila"><span>${k}</span><b class="mono">${libres[k]}</b></div><div class="pts" aria-hidden="true">${puntos}</div>`;
    };
    const reservas = s.reservas.filter((x) => x.clinica === c.id);
    const derivo = s.derivaciones.filter((d) => d.de === c.id);
    return `<div class="cam"><div class="fila"><b>${esc(c.nombre)}</b><span class="tag mono">${esc(c.id)}</span></div>
      ${fila('UCI')}${fila('EMERG')}${fila('GEN')}
      ${reservas.map((x) => `<p class="nota">Cama ${esc(x.cama)} reservada para ${esc(x.incidente)} (${mmss(x.t)})</p>`).join('')}
      ${derivo.map((d) => `<p class="nota aviso">Deriva a ${esc(d.a)}: ${esc(d.motivo)} (${mmss(d.t)})</p>`).join('')}
      ${c.derivar_a ? `<p class="nota">Si se queda sin cupo deriva a ${esc(c.derivar_a)}</p>` : ''}</div>`;
  }).join('');
}
