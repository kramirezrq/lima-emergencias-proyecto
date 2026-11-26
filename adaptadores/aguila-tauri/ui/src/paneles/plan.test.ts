import { describe, expect, it } from 'vitest';
import { derivar } from '../estado/derivar';
import type { Doctrina } from '../ipc/dto';
import type { Mensaje } from '../ipc/tipos';
import { htmlDePlan } from './plan';

const m = (t: number, e: Record<string, unknown>) => ({ t, origen: 'prueba', ...e }) as unknown as Mensaje;
const propuesto = (t: number, id: number): Mensaje => ({ t, origen: 'prueba', ev: 'PlanPropuesto', plan_id: id,
  asignaciones: [], flujo: 0, demanda_total: 0, deficit: [] });
const aprobado = (t: number, id: number) => m(t, { ev: 'PlanAprobado', plan_id: id });
const doctrina = (invalidar: boolean) =>
  ({ reglas: { requiere_aprobacion: true, permitir_invalidar_plan_aprobado: invalidar } }) as unknown as Doctrina;

describe('panel del plan (botones sí / no)', () => {
  // Sólo una sesión viva lista puede ofrecer botones habilitados.
  it('un plan propuesto ofrece aprobar y rechazar', () => {
    const html = htmlDePlan(derivar([propuesto(10, 1)]), 20, doctrina(true), null, { viva: true, enviando: false });
    expect(html).toContain('data-dec="aprobar" data-plan="1"');
    expect(html).toContain('data-dec="rechazar" data-plan="1"');
    expect(html).not.toContain('disabled');
  });

  it('en sólo lectura o durante envío los botones no aparentan estar disponibles', () => {
    const s = derivar([propuesto(10, 1)]);
    const historico = htmlDePlan(s, 20, doctrina(true), null);
    expect(historico).toContain('button disabled');
    expect(historico).toContain('Registro histórico');
    const enviando = htmlDePlan(s, 20, doctrina(true), null, { viva: true, enviando: true });
    expect(enviando).toContain('button disabled');
    expect(enviando).toContain('se espera el recibo');
    expect(enviando).not.toContain('Plan en vivo desde H1');
  });

  it('un fallo duro no se anuncia como una simple pausa ni habilita decisiones', () => {
    const html = htmlDePlan(derivar([propuesto(10, 1)]), 20, doctrina(true), null,
      { viva: false, enviando: false, fallada: true });
    expect(html).toContain('Sesión fallada: reinicie'); expect(html).toContain('button disabled');
  });

  // Invalidar un plan aprobado solo aparece si la doctrina lo permite.
  it('un plan aprobado ofrece invalidar solo si la doctrina lo permite', () => {
    const s = derivar([propuesto(10, 1), aprobado(20, 1)]);
    expect(htmlDePlan(s, 30, doctrina(true), null)).toContain('data-dec="invalidar" data-plan="1"');
    expect(htmlDePlan(s, 30, doctrina(false), null)).not.toContain('data-dec="invalidar"');
  });

  // El motivo se pide solo para el plan sobre el que se abrió el formulario.
  it('el formulario de motivo aparece solo para el plan abierto', () => {
    const s = derivar([propuesto(10, 1)]);
    const abierto = htmlDePlan(s, 20, doctrina(true), { accion: 'rechazar', planId: 1 });
    expect(abierto).toContain('id="motivo-plan"');
    expect(abierto).toContain('Confirmar rechazo');
    expect(htmlDePlan(s, 20, doctrina(true), { accion: 'rechazar', planId: 2 })).not.toContain('motivo-plan');
    expect(htmlDePlan(s, 20, doctrina(true), null)).not.toContain('motivo-plan');
  });

  // Sin plan no hay botones que apretar.
  it('sin plan no hay botones', () => {
    const html = htmlDePlan(derivar([]), 0, doctrina(true), null);
    expect(html).not.toContain('data-dec=');
    expect(html).toContain('Sin plan pendiente');
  });
});
