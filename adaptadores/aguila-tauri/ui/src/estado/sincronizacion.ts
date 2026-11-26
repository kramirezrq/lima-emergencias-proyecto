// Buffer de transporte, no de negocio: nunca reenvía decisiones al ejecutor.
import type { ActualizacionViva, EstadoDeSesion } from '../ipc/dto';
import { Almacen } from './almacen';

export class NecesitaInstantanea extends Error {}
export type MarcaDeLectura = ReadonlyMap<string, number>;

export class SincronizacionViva {
  private preparando = true;
  private pendientes: ActualizacionViva[] = [];
  private perdidas = new Map<string, number>();
  private mensajes = 0;
  private errores = new Map<string, number>();
  static readonly MAX_PAQUETES = 128;
  static readonly MAX_MENSAJES = 8192;

  constructor(private readonly almacen: Almacen) {}

  comenzar(): void { this.preparando = true; }
  marcaLectura(): MarcaDeLectura { return new Map(this.errores); }

  notificarError(id: string): boolean {
    if (!this.preparando && id !== this.almacen.sesionId) return false;
    this.errores.set(id, (this.errores.get(id) ?? 0) + 1);
    if (this.errores.size > 8) this.errores.delete(this.errores.keys().next().value!);
    return id === this.almacen.sesionId;
  }

  recibir(a: ActualizacionViva): boolean {
    if (!this.preparando && this.almacen.sesionId) return this.almacen.aplicarActualizacion(a);
    if (!Number.isSafeInteger(a.revision) || a.revision < 0 || !Array.isArray(a.mensajes)) {
      throw new Error('Paquete de sesión inválido.');
    }
    if (a.mensajes.length > SincronizacionViva.MAX_MENSAJES) {
      this.perdida(a);
      return false;
    }
    while (this.pendientes.length >= SincronizacionViva.MAX_PAQUETES
      || this.mensajes + a.mensajes.length > SincronizacionViva.MAX_MENSAJES) {
      const fuera = this.pendientes.shift()!;
      this.mensajes -= fuera.mensajes.length;
      this.perdida(fuera);
    }
    this.pendientes.push(a);
    this.mensajes += a.mensajes.length;
    return false;
  }

  /** Un snapshot y sus paquetes posteriores se validan antes de reemplazar la vista. */
  instalar(estado: EstadoDeSesion, marca: MarcaDeLectura = this.marcaLectura()): void {
    const id = estado.resumen.sesion_id;
    if (!id || !Number.isSafeInteger(estado.revision) || estado.revision < 0) {
      throw new Error('Instantánea sin época o revisión válida.');
    }
    if ((this.errores.get(id) ?? 0) !== (marca.get(id) ?? 0)) {
      throw new NecesitaInstantanea('Hubo un error después de consultar; se necesita estado posterior al error.');
    }
    const previa = this.almacen;
    const misma = previa.sesionId === id;
    const revision = misma ? Math.max(estado.revision, previa.revision) : estado.revision;
    if ((this.perdidas.get(id) ?? -1) > revision) {
      throw new NecesitaInstantanea('El buffer se desbordó: falta una instantánea más reciente.');
    }
    const candidata = new Almacen();
    if (misma && estado.revision < previa.revision) {
      candidata.nuevaSesion(previa.resumen!, previa.mensajes, previa.reloj, previa.revision, previa.fallada);
    } else {
      candidata.nuevaSesion(estado.resumen, estado.emitidos, estado.reloj, estado.revision, estado.fallada);
    }
    const cola = this.pendientes.filter((a) => a.sesion_id === id).sort((a, b) => a.revision - b.revision);
    try { for (const a of cola) candidata.aplicarActualizacion(a); }
    catch (e) { throw new NecesitaInstantanea(`No se pudo completar el registro: ${String(e)}`); }
    previa.nuevaSesion(candidata.resumen!, candidata.mensajes, candidata.reloj, candidata.revision, candidata.fallada);
    this.pendientes = [];
    this.perdidas.clear();
    this.mensajes = 0;
    this.preparando = false;
    this.errores = new Map([[id, this.errores.get(id) ?? 0]]);
  }

  get enEspera(): number { return this.pendientes.length; }

  private perdida(a: ActualizacionViva): void {
    this.perdidas.set(a.sesion_id, Math.max(this.perdidas.get(a.sesion_id) ?? -1, a.revision));
    // El shell tiene una sesión; no se mantiene un índice ilimitado de épocas ajenas.
    if (this.perdidas.size > 8) throw new NecesitaInstantanea('Demasiadas épocas pendientes; recargue la consola.');
  }
}
