// Botones sí / no del Comandante: llaman a los comandos del núcleo y muestran lo que respondan.
// No valida nada aquí: motivo vacío, doctrina o plan desconocido los decide el PuertoComandante.
import { comandos } from '../ipc/comandos';
import { abrirFormulario, formularioAbierto } from './plan';
import { envioDeDecision, type EnlacesDeDecision } from './envio';

export function conectarPlan(el: HTMLElement, e: EnlacesDeDecision): void {
  el.addEventListener('click', (ev) => {
    const boton = (ev.target as HTMLElement).closest<HTMLButtonElement>('button[data-dec]');
    if (!boton || boton.disabled || envioDeDecision.ocupada) return;
    try { e.sesionId(); } catch (error) { e.avisar(error); return; }
    const dec = boton.dataset.dec;
    const planId = Number(boton.dataset.plan);
    const cerrar = () => abrirFormulario(null);
    switch (dec) {
      case 'aprobar':
        void envioDeDecision.ejecutar((id) => comandos.aprobarPlan(planId, id), e, cerrar);
        break;
      case 'rechazar':
      case 'invalidar':
        abrirFormulario({ accion: dec, planId });
        e.pintar();
        el.querySelector<HTMLInputElement>('#motivo-plan')?.focus();
        break;
      case 'cancelar':
        cerrar();
        e.pintar();
        break;
      case 'confirmar': {
        const f = formularioAbierto();
        if (!f) break;
        const motivo = el.querySelector<HTMLInputElement>('#motivo-plan')?.value ?? '';
        const llamada = f.accion === 'rechazar'
          ? (id: string) => comandos.rechazarPlan(f.planId, motivo, id)
          : (id: string) => comandos.invalidarPlan(f.planId, motivo, id);
        void envioDeDecision.ejecutar(llamada, e, cerrar);
        break;
      }
    }
  });
}
