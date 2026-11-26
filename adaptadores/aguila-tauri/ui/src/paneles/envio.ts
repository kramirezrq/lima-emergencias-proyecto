// Serializa el gesto humano; no publica eventos ni calcula planes en la interfaz.
import type { ActualizacionViva } from '../ipc/dto';

export interface EnlacesDeDecision {
  sesionId: () => string;
  aplicar: (a: ActualizacionViva) => void;
  pintar: () => void;
  avisar: (e: unknown) => void;
}

export class EnvioDeDecision {
  ocupada = false;

  async ejecutar(
    llamada: (sesionId: string) => Promise<ActualizacionViva>,
    e: EnlacesDeDecision,
    alExito: () => void,
  ): Promise<boolean> {
    if (this.ocupada) return false;
    this.ocupada = true;
    try {
      e.pintar();
      const id = e.sesionId();
      const recibo = await llamada(id);
      if (e.sesionId() !== id || recibo.sesion_id !== id) {
        throw new Error('La decisión pertenece a una sesión anterior; no se aplica a la actual.');
      }
      e.aplicar(recibo);
      alExito();
      return true;
    } catch (error) {
      e.avisar(error);
      return false;
    } finally {
      this.ocupada = false;
      e.pintar();
    }
  }
}

export const envioDeDecision = new EnvioDeDecision();
