import { describe, expect, it } from 'vitest';
import { derivar } from '../estado/derivar';
import { reportesDudosos, textoDeResumen, unidadesSinSenal } from '../estado/alertas';
import type { Mensaje } from '../ipc/tipos';
import { htmlDeAlertas } from './alertas';

// Ayudas para armar mensajes de ejemplo.
const m = (t: number, e: Record<string, unknown>) => ({ t, origen: 'prueba', ...e }) as unknown as Mensaje;
const sinSenal = (t: number, unidad: string) => m(t, { ev: 'UnidadSinSenal', unidad, ultimo_nodo: 4, silencio_s: 40 });
const reporte = (t: number, detalle: string, confianza: number) =>
  m(t, { ev: 'ReporteDeCampo', unidad: 'AMB-02', categoria: 'Averia', nodo: 4, detalle, confianza });

describe('unidades sin señal (criterio 4)', () => {
  // Una unidad sin señal sale en la lista; al recuperar la señal, desaparece.
  it('aparece en la lista y sale cuando recupera la señal', () => {
    const s = derivar([m(5, { ev: 'UnidadEn', unidad: 'AMB-02', nodo: 4, restante_m: 900 }), sinSenal(30, 'AMB-02')], ['AMB-01', 'AMB-02']);
    expect(unidadesSinSenal(s)).toEqual(['AMB-02']);
    expect(htmlDeAlertas(s)).toContain('AMB-02');
    const recuperada = derivar([sinSenal(30, 'AMB-02'), m(50, { ev: 'SenalRecuperada', unidad: 'AMB-02', nodo: 6 })]);
    expect(unidadesSinSenal(recuperada)).toEqual([]);
    expect(htmlDeAlertas(recuperada)).toContain('Todas las unidades tienen señal');
  });
});

describe('reportes de campo dudosos (criterio 5)', () => {
  // Solo se marcan los reportes cuyo detalle empieza con «DUDOSO:».
  it('solo marca los que empiezan con «DUDOSO:»', () => {
    const s = derivar([reporte(10, 'DUDOSO: falla el motor', 0.4), reporte(20, 'llanta pinchada', 0.9)]);
    expect(reportesDudosos(s).map((r) => r.detalle)).toEqual(['DUDOSO: falla el motor']);
    const html = htmlDeAlertas(s);
    expect(html).toContain('falla el motor');
    expect(html).not.toContain('llanta pinchada');
  });

  // El texto que viene de la radio no puede meter HTML en la pantalla.
  it('escapa el texto del radio para no inyectar HTML', () => {
    const html = htmlDeAlertas(derivar([reporte(10, 'DUDOSO: <img src=x>', 0.2)]));
    expect(html).not.toContain('<img');
    expect(html).toContain('&lt;img');
  });
});

describe('resumen de la barra superior', () => {
  // Sin nada que revisar dice «Sin alertas»; con alertas cuenta cada tipo.
  it('dice «Sin alertas» cuando no hay nada y cuenta lo que hay', () => {
    expect(textoDeResumen(derivar([]))).toBe('Sin alertas');
    const s = derivar([sinSenal(30, 'AMB-02'), reporte(10, 'DUDOSO: a', 0.4), reporte(20, 'DUDOSO: b', 0.3)]);
    expect(textoDeResumen(s)).toBe('⚠ 1 sin señal · 2 reportes dudosos');
    expect(textoDeResumen(derivar([reporte(10, 'DUDOSO: a', 0.4)]))).toBe('⚠ 1 reporte dudoso');
  });
});
