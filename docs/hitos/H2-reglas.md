# Hito 2 · Reglas

Semana: 9. Responsable: Equipos.

## Objetivo

Los agentes aplican la doctrina y se conectan de a pares. Los contratos se congelan.

## Qué entrega cada equipo

| Equipo | Agente | Entrega |
|---|---|---|
| E1 | [Ambulancia](../agentes/E1-ambulancia.md) | Destino a hospital o clínica con camas (con E9) |
| E2 | [Bomberos](../agentes/E2-bomberos.md) | Demandas por tipo |
| E3 | [Policía](../agentes/E3-policia.md) | Pesos por tráfico e inundación |
| E3 | [Infraestructura](../agentes/E3-infraestructura.md) | Pesos por tráfico e inundación |
| E5 | [Despachador](../agentes/E5-despachador.md) | Flujo máximo con demandas |
| E8 | [Admisión](../agentes/E8-admision.md) | Voz a texto de llamadas y prueba de 20 audios |
| E9 | [Clínicas](../agentes/E9-clinicas.md) | Reserva y liberación de camas |
| E10 | [Enlace de campo](../agentes/E10-enlace-de-campo.md) | Radio con latencia, pérdida, acuse y reintentos (`OrdenConfirmada`, `OrdenSinRespuesta`) |

## Qué prepara el núcleo para este hito

- Congelar `lima-contratos` (incluidos los eventos de E10): desde aquí un cambio se acuerda con todos
- Publicar las métricas (tiempo medio de respuesta, FIFO)

## Se cierra cuando

- E1 elige destino con camas hablando con E9.
- E5 produce `PlanPropuesto` con flujo igual al oráculo `ford_fulkerson`.
- E8 pasa la prueba de 20 audios con WER ≤ 15 % (umbral propuesto).
- Ninguna cama se reserva dos veces en la prueba concurrente de E9.
- E10: con pérdida de radio 0 toda orden se confirma al primer intento; con pérdida 1 se agotan los reintentos y se publica `OrdenSinRespuesta`.

## Riesgos y dependencias

- Primer cruce real entre equipos: E1 con E9, E5 con E6.
- El WER depende de la calidad de los audios simulados.
