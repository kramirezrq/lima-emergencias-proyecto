> Confirmación posterior del cliente: **Windows11**. Arquitectura **x64 supuesta**, no confirmada.

# Águila viva — guía de aceptación en laptop

**Persona designada por el cliente. Windows11 confirmado; arquitectura x64 supuesta.** Este documento describe la prueba pendiente: no afirma que la pantalla, el instalador o el clic nativo hayan pasado. Si la laptop no es Windows x64, no ejecutar un binario de arquitectura/OS equivocado; informar para producir el correspondiente.

## Qué hace esta revisión

- Carga y reinicio reciben una instantánea del backend con época (`resumen.sesion_id`), agentes reales, registro y revisión. Reiniciar crea época nueva: no reproduce el Sí/No anterior.
- Cada mutación lleva `sesionId`. El recibo y `aguila://actualizacion` comparten paquete; la interfaz aplica época/cursor/revisión sin duplicar mensajes ni permitir que un recibo viejo deshaga una pausa nueva.
- Durante arranque, carga, reinicio y recuperación se conserva un **buffer acotado**. Instantánea y paquetes posteriores se validan juntos antes de actualizar la vista. Una propuesta que causa autoPausa no se pierde aunque llegue antes de la respuesta de `sesion_actual`.
- Una brecha, desborde o error requiere instantánea posterior. Sólo se relee el estado: **no se reintenta automáticamente una decisión** que pudo haberse aplicado en el ejecutor. Un fallo duro deshabilita decisiones/reloj y conserva Reiniciar como vía de recuperación.
- El clic queda pendiente hasta recibo y bloquea doble clic. El botón no mueve iconos ni pinta aprobación por su cuenta: el estado procede de los eventos de E5 y de la unidad.
- El catálogo sólo habilita composiciones disponibles de agentes reales. El escenario inicial es `aguila_aprobacion_humana`; no hay autoaprobador ni fallback silencioso a falsos.

## Preparación

1. Usar el binario identificado por el manifiesto de entrega y comprobar su SHA. Conservar archivo/versión exactos, fecha, Windows/arquitectura y persona que prueba.
2. Abrir Águila desde ese binario, no una maqueta HTML ni sólo Vite. Si falta WebView2 u otra dependencia, registrar el error; no dar por abierta la aplicación.
3. Elegir `aguila_aprobacion_humana`. Deben aparecer **AMB-01, AMB-02 y AMB-03**; incidente médico `INC-HUMANO` programado a **t=5s**. La simulación arranca pausada. Todos los datos del caso son simulados.

## A. Sí humano y movimiento por efecto

1. Pulsar **Iniciar** (o cinco pasos de1tick). Al llegar al incidente/propuesta, el sistema se **autopausa para lectura**.
2. Antes de aprobar, comprobar en el registro que hay `PlanPropuesto` de E5 y **ningún `UnidadAsignada` ni avance de viaje**. Puede haber posiciones iniciales `UnidadEn` con `restante_m=0`: no equivalen a movimiento autorizado.
3. Capturar la propuesta y el mapa sin viaje. Descargar un primer JSON mediante **Descargar registro JSON** para conservar época, revisión y eventos anteriores al Sí.
4. Pulsar **Aprobar plan** una sola vez. El envío debe permanecer pendiente hasta recibo. Deben aparecer `PlanAprobado` de Comandante y la orden `UnidadAsignada` de Despachador; no basta un IPC200 o un botón que cambie de color.
5. La aprobación **reanuda el reloj**. En el próximo tick debe verse `UnidadEn` del agente ambulancia asignado con viaje/posición actualizados, y el mapa debe reflejar esos datos. No se espera que las tres ambulancias salgan: manda la asignación del plan. Si aparece una propuesta nueva, vuelve a autopausarse para lectura.
6. Descargar otro registro de esa **misma época** y adjuntarlo con captura/video del clic y del efecto. La descarga es local del WebView mediante Blob/archivoJSON: no usa un servidor, plugin ni acceso arbitrario al disco. El JSON no acredita por sí solo que hubo clic nativo.

## B. No, repropuesta e invalidación

1. Pulsar **Reiniciar**; comprobar época nueva en el JSON descargado, aun si vuelve a usarse `plan_id=1`.
2. Avanzar a la propuesta y pulsar **Rechazar…**. Confirmar primero motivo vacío: debe mostrar error, sin `PlanRechazado` u órdenes inventadas. Luego poner un motivo y confirmar: debe registrarse rechazo y una repropuesta que **no se ejecuta sin otro Sí**.
3. Aprobar la nueva propuesta y, durante el viaje, usar **Invalidar…** si la doctrina lo permite. Debe registrarse invalidación y cesar el avance del plan. Si la doctrina lo prohíbe, la operación se rechaza sin insertar un evento falso.
4. Probar doble clic: una sola decisión efectiva y sin órdenes duplicadas. Recargar la interfaz no debe reenviar decisiones históricas. Pausa y paso deben preservar orden, reloj y registro.
5. Cerrar la ventana durante una sesión y volver a abrir el binario. Conservar evidencia de salida y reapertura; el hook/Drop leído no reemplaza comprobar que no quedó otra ventana/proceso o sesión vieja operativa.

El caso base demuestra el Sí/No y el movimiento de E1; **no acredita por sí solo ingreso hospitalario, reserva de cama o todo E1/E9**, que tiene una aceptación separada.

## C. Segundo caso: cierre y alertas producidos por agentes reales

Elegir **`aguila_alertas_en_vivo`** (otra época) y descargar su registro; no reutilizar el JSON del caso A. Conserva las tres ambulancias y el incidente médico a5s, con InfraestructuraE3 y EnlaceE10 reales en la composición.

1. Iniciar y esperar la propuesta/autopausa a5s. Aprobar como en el caso A: el Sí reanuda el reloj y la ambulancia asignada comienza a moverse con el próximo tick.
2. Avanzar hasta el comando de cierre programado a **t=12s**, arista0, por40s. Debe verse `OrdenCierre` de la entrada y luego **`CalleCerrada` producida por Infraestructura real**; comprobar la capa de esa calle. Más adelante comprobar `CalleReabierta` de Infraestructura y que la marca se retire. Tomar las marcas de tiempo efectivas del registro, no asumir latencia cero.
3. A **t=15s** entra `MensajeRadio` para AMB-01 con el texto simulado «DUDOSO: aviso simulado sin modelo conectado; revisar antes de actuar». Comprobar el `ReporteDeCampo` producido por E10 y su marca/lista de revisión en pantalla.
4. El escenario declara pérdida de GPS de **AMB-01 en[8,70)s**. La falla simulada sólo filtra las salidas `UnidadEn` de ese actor real; no fabrica `UnidadSinSenal`. E10 debe detectar el silencio al vencer su umbral y producir ese evento; entonces la unidad se dibuja distinta y se lista sin señal. Si vuelve telemetría tras70s, comprobar `SenalRecuperada` y retirada de alerta; no exigir recuperación sin un nuevo ping: E5 puede haber detenido el plan y el vehículo ya no publicar posiciones. El vehículo puede seguir su recorrido aunque la pantalla no reciba posiciones: no es una avería mecánica ni una prueba de pérdida de red física.
5. E5 puede volver a proponer y **autopausar** por cambios del escenario. Usar **+1tick/Paso** para alcanzar los instantes de cierre, radio y silencio sin inventar aprobaciones ni ejecutar automáticamente la repropuesta. Sólo dar otro Sí si se está probando explícitamente ese nuevo plan.
6. Descargar JSON de la misma época antes/después de los efectos y adjuntarlo con capturas/video del cierre, aviso dudoso y pérdida/recuperación de señal. Las posiciones y marcas deben corresponder a esos mensajes del registro.

**Límites del segundo caso:** el productor E10 es real, pero no tiene un modelo conectado aquí; el prefijo DUDOSO lo aporta el texto simulado. Este caso **no acredita clasificación LLM, ASR acústico, detección autónoma de incertidumbre, red física ni todo E10**. Tampoco acredita un desvío de ambulancia ante el cierre: se prueba el evento y su pintado según la política vigente. La prueba backend de los productores no sustituye la **aceptación laptop pendiente de su pintado**. Si alguno no aparece, conservar el registro y anotarlo como fallo/pendiente; no inyectar salidas manuales en F12 para conseguir la captura.

## D. Bomberos: Sí/No y detención del plan (sucesor F03)

Este apartado corresponde sólo al sucesor que integra F03, no al ZIP de pruebas anterior.

1. Elegir `aguila_bomberos_supervisado`. Son tres Bomberos reales desde nodo0 hacia un incendio en nodo11; sólo hay entrada `IncidenteReportado`, sin órdenes ni aprobaciones guionadas. El reloj usa ticks de1s y horizonte600s. Descargar JSON de la nueva época.
2. Iniciar o avanzar hasta la propuesta a10s. Antes del Sí no debe haber `UnidadAsignada` ni GPS de movimiento. Pulsar **Rechazar…** con motivo: la nueva propuesta no ejecuta ninguna unidad sin otro Sí.
3. Reiniciar y llegar a la propuesta a10s. Pulsar **Aprobar plan** una vez. Deben aparecer `PlanAprobado` del Comandante y las órdenes `UnidadAsignada` de E5 real para ese plan; al avanzar deben existir posiciones reales de los Bomberos asignados. No basta ver el botón cambiar.
4. Durante el viaje (por ejemplo a25s), pausar y **Invalidar…** el plan aprobado con motivo. Conservar el recibo `PlanInvalidado`. Avanzar15s mediante pasos: no debe producirse nuevo movimiento del plan cancelado. Una repropuesta puede existir, pero no se ejecuta sin un Sí nuevo. No dar ese Sí durante esta comprobación.
5. Descargar JSON de esa misma época antes/después y guardar vídeo/capturas de los clics y posiciones. Probar época antigua tras reiniciar: no puede aprobar el plan de una sesión nueva. Cerrar y reabrir como en B.

La prueba automática pasa por el mismo puerto `SesionViva`, con E5/E2 reales, y conserva el refutador original. **No sustituye el clic nativo de esta sección.** F03 detiene sólo las unidades vinculadas al plan, respeta la doctrina y no presenta la cancelación como avería. No acredita un E7 distribuido en esta composición de Águila.

**Reserva conservada de E2:** la igualdad exacta entre Sim/Tokio no se acredita con avería en tick20: hay un GPS en vuelo de Sim, producido antes de que el actor reciba la invalidación. Fuera de frontera20.5 hay igualdad; no se filtra el GPS ni se cambia el motor para ocultar la diferencia. Esta reserva sigue al juez.

Un error de WebGL debe quedar visible; tener paneles operativos no equivale a mapa aceptado.

## Pruebas automáticas y límites

Pruebas de desarrollo desde `adaptadores/aguila-tauri/ui`, con Node y
las dependencias del repositorio disponibles; no son pasos para abrir el binario:

```sh
npm ci --no-audit --no-fund
npm test
npm run typecheck
npm run build
```

El expediente principal conserva recibos y salida de la revisión realmente construida. Pruebas IPC/mock, buffer, exportación y reducer son verificaciones sin pantalla; una CLI, screenshot sintética o Xvfb no sustituyen el clic del binario nativo. Al finalizar, adjuntar SHA del binario, JSON de las mismas épocas, fecha/OS, capturas/video y resultado de cada paso. La aprobación de seguridad y el juez siguen siendo gates separados.
