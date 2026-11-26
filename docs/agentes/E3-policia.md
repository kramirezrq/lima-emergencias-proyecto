# E3 · Policía

Crate: `agentes/policia` (`agente-policia`). Puerto: PlanificadorDeRuta.

## Qué hace

Las patrullas de la PNP atienden incidentes de seguridad y actúan de oficio. Reciben la asignación, calculan su ruta y reportan su posición.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `CalleCerrada` | `{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}` |
| `CalleReabierta` | `{"ev":"CalleReabierta","arista":1}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `UnidadAveriada` | `{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- incidentes.robo
- incidentes.accidente

## Algoritmo

A* propio. Mismo contrato que E1 y E2; comparte el oráculo `petgraph::algo::astar`.

## Entrada y salida de ejemplo

Entrada:

```text
{"ev":"UnidadAsignada","t":95.0,"unidad":"PAT-04","incidente":"INC-030"}
```

Salida:

```text
{"ev":"UnidadEn","t":100.0,"unidad":"PAT-04","nodo":208,"restante_m":950.0}
```

## Criterios de aceptación

- Misma ruta de costo que el oráculo.
- Ninguna ruta usa una arista cerrada.
- En robo con flagrancia, el serenazgo la apoya y la PNP conduce.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, E3-infraestructura (cierres).
- Falsos para probar solo: — (usa el escenario)

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Policía cierra calles; mapa con pesos |
| 9 | Pesos por tráfico e inundación |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Publica los cambios a todas las réplicas |

## Fuera de alcance

Cierres de calle (es del agente Infraestructura, del mismo equipo).

## Sustento

La PNP tiene la conducción operativa del patrullaje integrado (Ley 27933, Ley 31297).

## Cómo empezar

1. `cargo test -p agente-policia`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/policia/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
