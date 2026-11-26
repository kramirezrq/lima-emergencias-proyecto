// Descarga local del WebView: no acceso arbitrario al disco, plugin, servidor o comandos IPC.
import { Almacen } from './almacen';

export function prepararRegistro(a: Almacen, fecha = new Date().toISOString()): { nombre: string; json: string } {
  if (!a.resumen || !a.sesionId) throw new Error('No hay una sesión viva cuyo registro se pueda descargar.');
  if (a.transicion) throw new Error('Espere a que termine el cambio de sesión antes de descargar.');
  const id = a.sesionId;
  const nombre = `aguila-${id.replace(/[^a-zA-Z0-9_-]/g, '_').slice(0, 120)}-r${a.revision}.json`;
  const json = JSON.stringify({ esquema: 'aguila-registro-vivo-v1', exportado_en: fecha,
    sesion_id: id, revision: a.revision, resumen: a.resumen, reloj: a.reloj,
    fallada: a.fallada, vista_sincronizada: a.viva || (a.fallada && a.puedeReiniciar),
    mensajes: a.mensajes,
    alcance: 'Registro de la sesión. La descarga no acredita por sí sola aceptación de pantalla ni clic nativo.',
  }, null, 2);
  return { nombre, json };
}

export function descargarRegistro(a: Almacen): void {
  const { nombre, json } = prepararRegistro(a);
  const url = URL.createObjectURL(new Blob([json], { type: 'application/json;charset=utf-8' }));
  const enlace = document.createElement('a');
  enlace.href = url; enlace.download = nombre;
  document.body.append(enlace); enlace.click(); enlace.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
