// Única fuente de verdad de la interfaz: los mensajes recibidos, el resumen del escenario y el reloj.
// Todo lo demás se deriva con `derivar` en cada redibujo.
import type { ActualizacionViva, ResumenDeEscenario, Reloj } from '../ipc/dto';
import type { Mensaje } from '../ipc/tipos';
import { derivar, type Estado } from './derivar';

type Oyente = () => void;

export class Almacen {
  mensajes: Mensaje[] = [];
  resumen: ResumenDeEscenario | null = null;
  reloj: Reloj = { t: 0, duracion_s: 0, velocidad: 10, corriendo: false, terminado: false };
  private cache: Estado | null = null;
  private oyentes = new Set<Oyente>();
  private pendiente = false;
  private ultimaFirma: string | null = null;
  revision = 0;
  fallada = false;
  transicion = false;
  private desconectada = false;

  get sesionId(): string | null {
    const id = this.resumen?.sesion_id;
    return this.resumen?.modo === 'vivo' && typeof id === 'string' && id.trim() && id.length <= 256 ? id : null;
  }

  get viva(): boolean { return this.sesionId !== null && !this.transicion && !this.desconectada && !this.fallada; }

  get puedeReiniciar(): boolean { return this.sesionId !== null && !this.transicion && !this.desconectada; }

  exigirSesionParaReinicio(): string {
    if (!this.puedeReiniciar) throw new Error('No hay una sesión disponible para reiniciar.');
    return this.sesionId!;
  }

  exigirSesionViva(): string {
    if (!this.viva) throw new Error('No hay una sesión viva lista para recibir comandos.');
    return this.sesionId!;
  }

  fijarTransicion(valor: boolean): void { this.transicion = valor; this.cambio(); }
  marcarError(): void { this.desconectada = true; this.cambio(); }

  /** Estado derivado, recalculado solo si cambiaron los mensajes. */
  get estado(): Estado {
    this.cache ??= derivar(this.mensajes, this.resumen?.unidades.map((u) => u.id) ?? []);
    return this.cache;
  }

  nuevaSesion(resumen: ResumenDeEscenario, emitidos: Mensaje[] = [], reloj?: Reloj, revision = 0, fallada = false): void {
    this.fallada = fallada;
    this.desconectada = false;
    this.revision = revision;
    this.ultimaFirma = null;
    this.resumen = resumen;
    this.mensajes = [...emitidos];
    this.reloj = reloj ?? { t: 0, duracion_s: resumen.duracion_s, velocidad: this.reloj.velocidad, corriendo: false, terminado: false };
    this.cambio();
  }

  /** Recibo IPC y evento comparten el paquete: aplicar ambos nunca duplica el registro. */
  aplicarActualizacion(a: ActualizacionViva): boolean {
    if (!this.sesionId || a.sesion_id !== this.sesionId) return false;
    if (!Number.isSafeInteger(a.revision) || a.revision < 0) throw new Error('Revisión inválida.');
    if (a.revision < this.revision) return false;
    const firma = JSON.stringify(a);
    if (a.revision === this.revision) {
      if (this.ultimaFirma && firma !== this.ultimaFirma) throw new Error('Revisión duplicada con datos distintos.');
      return false;
    }
    if (!Number.isSafeInteger(a.desde) || a.desde < 0 || a.desde > this.mensajes.length) {
      throw new Error('Falta un tramo del registro; se debe recuperar la sesión actual.');
    }
    const solapados = Math.min(this.mensajes.length - a.desde, a.mensajes.length);
    for (let i = 0; i < solapados; i++) {
      if (JSON.stringify(this.mensajes[a.desde + i]) !== JSON.stringify(a.mensajes[i])) {
        throw new Error('El recibo no coincide con el registro confirmado.');
      }
    }
    const r = a.reloj;
    if (![r.t, r.duracion_s, r.velocidad].every(Number.isFinite) || r.t < this.reloj.t || r.t > r.duracion_s
      || r.velocidad <= 0 || r.velocidad > 100 || typeof r.corriendo !== 'boolean' || typeof r.terminado !== 'boolean') {
      throw new Error('El reloj recibido no corresponde a esta sesión.');
    }
    this.mensajes.push(...a.mensajes.slice(solapados));
    this.reloj = r;
    this.revision = a.revision;
    this.ultimaFirma = firma;
    this.cambio();
    return true;
  }

  recibir(m: Mensaje): void {
    this.mensajes.push(m);
    this.cambio();
  }

  fijarReloj(r: Reloj): void {
    // Al reiniciar, el reloj vuelve a 0 y el núcleo reenviará todo el registro desde el principio.
    if (r.t < this.reloj.t) this.mensajes = [];
    this.reloj = r;
    this.cambio();
  }

  suscribir(f: Oyente): () => void {
    this.oyentes.add(f);
    return () => this.oyentes.delete(f);
  }

  /** Agrupa ráfagas de mensajes en un solo redibujo por cuadro. */
  private cambio(): void {
    this.cache = null;
    if (this.pendiente) return;
    this.pendiente = true;
    const avisar = () => { this.pendiente = false; this.oyentes.forEach((f) => f()); };
    if (typeof requestAnimationFrame === 'function') requestAnimationFrame(avisar); else queueMicrotask(avisar);
  }
}
