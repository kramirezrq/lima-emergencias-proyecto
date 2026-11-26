import { describe, expect, it } from 'vitest';
import { aplanar, esSupuesto } from './doctrina';

describe('doctrina', () => {
  it('aplana objetos anidados en rutas con puntos', () => {
    expect(aplanar({ reglas: { requiere_aprobacion: true, reserva_minima: { ambulancia: 1 } } })).toEqual([
      ['reglas.requiere_aprobacion', true], ['reglas.reserva_minima.ambulancia', 1],
    ]);
  });

  it('reconoce supuestos con comodín y por prefijo', () => {
    const supuestos = ['incidentes.*.demanda', 'reglas.reserva_minima', 'tiempo_max_respuesta_s'];
    expect(esSupuesto('incidentes.robo.demanda.policia', supuestos)).toBe(true);
    expect(esSupuesto('incidentes.robo.notificar', supuestos)).toBe(false);
    expect(esSupuesto('reglas.reserva_minima.ambulancia', supuestos)).toBe(true);
    expect(esSupuesto('reglas.requiere_aprobacion', supuestos)).toBe(false);
    expect(esSupuesto('tiempo_max_respuesta_s.medico', supuestos)).toBe(true);
  });
});
