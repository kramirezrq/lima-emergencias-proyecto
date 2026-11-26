// Datos capturados por el CLI del mismo SesionViva del shell. No se fabrica un productor aquí.
import { readFileSync } from 'node:fs';
import type { ActualizacionViva, EstadoDeSesion } from '../ipc/dto';

interface ErrorCapturado { error: string }
interface CierreCapturado { cerrada: boolean; mensajes: number }
export type RespuestaCapturada = ActualizacionViva | EstadoDeSesion | ErrorCapturado | CierreCapturado;
export interface EscenarioCapturado {
  nombre: string;
  inicial: EstadoDeSesion;
  pasos: { accion: string; respuesta: RespuestaCapturada }[];
}
interface Captura {
  schema: number; origen: string; at: string; escenarios: EscenarioCapturado[];
}

export const captura: Captura = JSON.parse(readFileSync(new URL('../fixtures/runtime-capturado.json', import.meta.url), 'utf8'));
if (captura.schema !== 1 || !Array.isArray(captura.escenarios) || !Number.isFinite(Date.parse(captura.at))) {
  throw new Error('La captura del runtime no tiene el esquema esperado.');
}

export function escenarioCapturado(nombre: string): EscenarioCapturado {
  const e = captura.escenarios.find((e) => e.nombre === nombre);
  if (!e) throw new Error(`No se capturó el escenario ${nombre}.`);
  return e;
}

export function respuestaCapturada(e: EscenarioCapturado, indice: number, accion?: string): RespuestaCapturada {
  const p = e.pasos[indice];
  if (!p || (accion && p.accion !== accion)) throw new Error(`El paso ${indice} no corresponde a ${accion}.`);
  return p.respuesta;
}

export function paqueteCapturado(e: EscenarioCapturado, indice: number, accion?: string): ActualizacionViva {
  const r = respuestaCapturada(e, indice, accion);
  if (!('desde' in r) || !Array.isArray(r.mensajes)) throw new Error(`El paso ${indice} no es un paquete vivo.`);
  return r;
}

export function snapshotCapturado(e: EscenarioCapturado, indice: number): EstadoDeSesion {
  const r = respuestaCapturada(e, indice, 'reiniciar');
  if (!('resumen' in r)) throw new Error(`El paso ${indice} no es una instantánea.`);
  return r;
}
