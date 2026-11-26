import { expect, it } from 'vitest';
import { derivar } from '../estado/derivar';
import type { Mensaje } from '../ipc/tipos';
import { pintarIncidentes } from './consola';
it('llama despacho al tiempo de asignación, no a la llegada', () => {
  const registro = [
    { t: 5, origen: 'prueba', ev: 'IncidenteReportado', id: 'I', tipo: 'medico', nodo: 6, distrito: 'Surco', gravedad: 4, nivel_emergencia: 1, heridos: 1 },
    { t: 5, origen: 'despachador', ev: 'UnidadAsignada', unidad: 'AMB-01', incidente: 'I' },
    { t: 105, origen: 'AMB-01', ev: 'UnidadEn', unidad: 'AMB-01', nodo: 6, restante_m: 0 },
  ] as unknown as Mensaje[];
  const s = derivar(registro);
  const el = { innerHTML: '' } as HTMLElement;
  pintarIncidentes(el, s, 200, null);
  expect(s.respuesta.get('I')).toBe(0);
  expect(el.innerHTML).toContain('Despachado en');
  expect(el.innerHTML).toContain('00:00');
  expect(el.innerHTML).not.toContain('Respondido en');
});
