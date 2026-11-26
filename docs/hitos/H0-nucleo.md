# Hito 0 · Núcleo

Semana: 7 (antes de que los equipos escriban código). Responsable: Profesor.

## Objetivo

Dejar listo todo lo que los equipos comparten, para que cada uno pruebe su agente solo.

## Qué entrega el núcleo

- `contratos`: eventos, tipos, `Agente`, puertos, `Doctrina`, `MapaDeLima` ✔
- `simulador` determinista y `falsos` (`TriajeFalso`, `ClinicaFalsa`, `UnidadFalsa`, `TranscriptorGrabado`, `InterpreteGrabado`) ✔
- `datos/doctrina.json` v2 con esquema; nombres de eventos fijados ✔
- Mapa de ejemplo y escenario `incendio_con_heridos` ✔
- Un documento y un crate de arranque por agente ✔
- Mapa real de Santiago de Surco y distritos vecinos (`datos/mapa_surco.json`) ✔
- Los otros 14 escenarios dorados (2 corren con los falsos; 13 esperan a los agentes reales, campo `requiere`) ✔
- Métricas: tiempo medio de respuesta y comparación con FIFO ✔
- Conversión de referencia `MapaDeLima` a `petgraph` (`adaptadores/grafo`) ✔
- E10 (Enlace de campo): eventos `MensajeRadio`, `ReporteDeCampo`, `UnidadSinSenal`, `SenalRecuperada`, `OrdenConfirmada` y `OrdenSinRespuesta` en `contratos`; bloque `enlace` en `datos/doctrina.json` y su esquema; puerto `InterpreteDeRadio`; falsos `UnidadFalsa`, `TranscriptorGrabado` e `InterpreteGrabado` con `datos/radio_grabada.json`; crate de arranque `agentes/enlace-de-campo`; y dos escenarios dorados (`ambulancia_sin_senal_en_tunel`, `radio_averia_y_orden_embebida`) con `requiere` ✔

## Se cierra cuando

- `cargo test --workspace` pasa sin fallas.
- Cada equipo clona el repositorio, corre `cargo test -p agente-<nombre>` y ve verde la prueba de suscripción.
- Los 15 escenarios dorados están en `escenarios/`.

## Riesgos y dependencias

- Si cambian los contratos después de entregarlos, todos los equipos rehacen trabajo: se congelan en el hito 2.
- El mapa de ejemplo es de juguete: sin el mapa real, los tiempos de ruta no son comparables.
