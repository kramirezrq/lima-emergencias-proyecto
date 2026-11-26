# Hito 3 · Aproximación

Semana: 10. Responsable: Equipos.

## Objetivo

Se miden las aproximaciones contra el óptimo y se completan las derivaciones.

## Qué entrega cada equipo

| Equipo | Agente | Entrega |
|---|---|---|
| E4 | [Serenazgo](../agentes/E4-serenazgo.md) | Cobertura aproximada |
| E4 | [Cobertura](../agentes/E4-cobertura.md) | Cobertura aproximada |
| E5 | [Despachador](../agentes/E5-despachador.md) | Doctrina en JSON (ya viene en `datos/doctrina.json`: solo la carga) |
| E6 | [Triaje](../agentes/E6-triaje.md) | Triaje aproximado y comparación con el óptimo |
| E8 | [Admisión](../agentes/E8-admision.md) | Muse Spark validado con tipos |
| E9 | [Clínicas](../agentes/E9-clinicas.md) | Derivación entre clínicas |
| E10 | [Enlace de campo](../agentes/E10-enlace-de-campo.md) | Audio de radio con voz a texto y LLM validado con tipos (`MensajeRadio` a `ReporteDeCampo`) |

## Qué prepara el núcleo para este hito

- Entregar la comparación de referencia contra FIFO
- Preparar casos pequeños para fuerza bruta

## Se cierra cuando

- E4: cobertura con tamaño ≤ (ln n + 1)·óptimo en instancias de ≤ 15 zonas.
- E6: razón de aproximación dentro de la cota y mejor tiempo medio que FIFO en 8 de 10 escenarios.
- E9: la derivación en cadena termina.
- E8: Muse Spark devuelve JSON validado; el inválido se reintenta.
- E10: con `TranscriptorGrabado` e `InterpreteGrabado`, WER ≤ 20 % en 10 audios de radio y un mensaje de avería genera `ReporteDeCampo` y `UnidadAveriada`; la confianza baja se marca «DUDOSO:»; una salida inválida o una instrucción embebida no publica nada peligroso.

## Riesgos y dependencias

- Los umbrales de aceptación son propuestas; se ajustan al ver los primeros resultados.
- Muse Spark: disponibilidad en Perú sin confirmar; el plan B es Muse Glimmer.
- E10 usa voz a texto y el LLM en cada mensaje de radio: con 10 equipos la cuota compartida es el cuello de botella; sus pruebas usan respuestas grabadas.
