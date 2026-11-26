import { describe, expect, it } from 'vitest';
import type { Mensaje } from '../ipc/tipos';
import { pintarRegistro, resumen } from './registro';

const m = (t: number, e: Record<string, unknown>) => ({ t, origen: 'prueba', ...e }) as unknown as Mensaje;
const reporte = (t: number, detalle: string) =>
  m(t, { ev: 'ReporteDeCampo', unidad: 'AMB-02', categoria: 'Averia', nodo: 4, detalle, confianza: 0.4 });
const filtro = { familia: 'todos', verUnidadEn: false, verJson: false } as const;

describe('registro de eventos', () => {
  // La etiqueta DUDOSO sale solo en el reporte que E10 marcó, y el texto no repite el prefijo.
  it('marca como DUDOSO solo los reportes dudosos', () => {
    const el = { innerHTML: '' } as HTMLElement;
    pintarRegistro(el, [reporte(10, 'DUDOSO: falla el motor'), reporte(20, 'llanta pinchada')], filtro);
    expect(el.innerHTML.match(/>DUDOSO</g)).toHaveLength(1);
    expect(el.innerHTML).toContain('falla el motor');
    expect(resumen(reporte(10, 'DUDOSO: falla el motor'))).not.toContain('DUDOSO');
  });
});
