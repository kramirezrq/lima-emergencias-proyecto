# E3 · Infraestructura

Crate: `agentes/infraestructura` (`agente-infraestructura`). Puerto: —.

## Qué hace

Es el dueño del estado de las calles. Convierte cada `OrdenCierre` del simulador en `CalleCerrada` o `CalleReabierta` y mantiene los pesos del grafo. Ambulancias y bomberos quedan exceptuados de los cierres.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `OrdenCierre` | `{"ev":"OrdenCierre","arista":1,"motivo":"x","emisor":"MML"}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `CalleCerrada` | `{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}` |
| `CalleReabierta` | `{"ev":"CalleReabierta","arista":1}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- — (no lee la doctrina)

## Algoritmo

Actualización de aristas sobre `petgraph::stable_graph::StableGraph`, para que los índices no cambien al cerrar calles. Pruebas de propiedades con `proptest`.

## Entrada y salida de ejemplo

Entrada:

```text
{"ev":"OrdenCierre","t":90.0,"arista":57,"motivo":"buzo en Av. Primavera","duracion_s":600,"emisor":"MML"}
```

Salida:

```text
{"ev":"CalleCerrada","t":90.0,"arista":57,"motivo":"buzo en Av. Primavera","emisor":"MML","latencia_s":45.0,"confiabilidad":0.9}
```

## Criterios de aceptación

- 0 rutas con arista cerrada en 1000 casos de `proptest`, salvo ambulancias y bomberos.
- Al reabrir, la arista recupera su peso original.
- Cerrar la única calle a un hospital deja el destino inalcanzable sin colgar el sistema.
- Una `CalleCerrada` sin `OrdenCierre` previo es un error.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`. Todos los agentes consumen sus eventos.
- Falsos para probar solo: —

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Mapa con pesos |
| 9 | Pesos por tráfico e inundación |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Publica los cambios a todas las réplicas |

## Fuera de alcance

Decidir si un cierre es correcto: el sistema propone rutas alternas y la autoridad vial decide.

## Sustento

No hay un emisor único de cierres en Lima (MML, ATU, PNP, distritos); por eso cada cierre trae `emisor`, `latencia_s` y `confiabilidad`.

## Cómo empezar

1. `cargo test -p agente-infraestructura`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/infraestructura/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
