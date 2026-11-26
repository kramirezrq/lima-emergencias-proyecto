# Hito 1 · Base

Semana: 7. Responsable: Equipos.

## Objetivo

Cada agente tiene su primer comportamiento verificable con el simulador.

## Qué entrega cada equipo

| Equipo | Agente | Entrega |
|---|---|---|
| E1 | [Ambulancia](../agentes/E1-ambulancia.md) | Ambulancia con A* |
| E2 | [Bomberos](../agentes/E2-bomberos.md) | Bomberos con A* |
| E3 | [Policía](../agentes/E3-policia.md) | Policía cierra calles; mapa con pesos |
| E3 | [Infraestructura](../agentes/E3-infraestructura.md) | Mapa con pesos |
| E4 | [Serenazgo](../agentes/E4-serenazgo.md) | Serenazgo en su subgrafo |
| E5 | [Despachador](../agentes/E5-despachador.md) | Contrato de asignación |
| E6 | [Triaje](../agentes/E6-triaje.md) | Diagnóstico del problema de prioridades |
| E7 | [Consenso](../agentes/E7-consenso.md) | Diseño del log de eventos |
| E8 | [Admisión](../agentes/E8-admision.md) | Reporte a Incidente con reglas |
| E9 | [Clínicas](../agentes/E9-clinicas.md) | Modelo de camas y especialidades |
| E10 | [Enlace de campo](../agentes/E10-enlace-de-campo.md) | Detección de silencio de GPS (`UnidadSinSenal`, `SenalRecuperada`) |

## Qué prepara el núcleo para este hito

- Entregar el mapa real y los escenarios dorados
- Revisar con cada equipo su prueba de suscripción

## Se cierra cuando

- La prueba de suscripción pasa y hay al menos una prueba real por agente.
- A* de E1, E2, E3 y E4 coincide con `petgraph::algo::astar` en 100 pares.
- E5 y E6 trabajan con `TriajeFalso` y `ClinicaFalsa`, sin esperar a los demás.
- E10: una unidad que calla más de `silencio_max_s` genera un solo `UnidadSinSenal`, y `UnidadEn` posterior genera `SenalRecuperada`.

## Riesgos y dependencias

- E5 necesita `PrioridadIncidente`; mientras E6 no entregue, usa `TriajeFalso`.
- E1 necesita el destino de E9; usa `ClinicaFalsa`.
- E10 necesita los eventos nuevos en `contratos` (ver Hito 0); sin ellos no puede publicar `UnidadSinSenal`.
