# E1 · Ambulancia

Crate: `agentes/ambulancia` (`agente-ambulancia`). Puerto: PlanificadorDeRuta.

## Qué hace

Cada ambulancia recibe su asignación, calcula la ruta al incidente y luego a la clínica, y reporta su posición hasta llegar. Respeta el tipo de ambulancia (I a III) que viene en la asignación.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `CalleCerrada` | `{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}` |
| `CalleReabierta` | `{"ev":"CalleReabierta","arista":1}` |
| `CamasDisponibles` | `{"ev":"CamasDisponibles","clinica":"CLI-1","libres":{"UCI":1,"EMERG":1,"GEN":1}}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `UnidadAveriada` | `{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- incidentes.*.demanda (solo lectura)
- triaje_nts042.*.ambulancia

## Algoritmo

A* propio sobre el grafo de calles, con heurística de distancia (haversine entre nodos) dividida por la velocidad máxima. Convierte `MapaDeLima` a `petgraph` en su adaptador. Oráculo de prueba: `petgraph::algo::astar` (solo en `dev-dependencies`).

## Entrada y salida de ejemplo

Entrada:

```text
{"ev":"UnidadAsignada","t":12.0,"unidad":"AMB-02","incidente":"INC-017","destino":"CLI-03","tipo_ambulancia":"III"}
```

Salida:

```text
{"ev":"UnidadEn","t":35.0,"unidad":"AMB-02","nodo":412,"restante_m":2840.5}
```

## Criterios de aceptación

- Mismo costo de ruta que el oráculo en 100 pares aleatorios de nodos.
- Llega en t ≤ largo/velocidad + 1 tick.
- Una calle cerrada no la desvía: la ambulancia está exceptuada de los cierres y pasa siempre.
- Conserva el `tipo_ambulancia` hasta llegar.
- Escenario «4 ambulancias, 4 emergencias» (la reserva deja 3 asignables) sin choques de asignación.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, el mapa, E9 (destino; usa `ClinicaFalsa` mientras tanto) y E3 (cierres).
- Falsos para probar solo: `ClinicaFalsa`

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Ambulancia con A* |
| 9 | Destino a hospital o clínica con camas (con E9) |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Sigue operando si cae la central |

## Fuera de alcance

Elegir a qué emergencia ir (lo decide E5).

## Sustento

Ambulancias tipo I a III: NTS 051-MINSA. El destino lo confirma un médico regulador (humano o simulado), como en el SAMU.

## Cómo empezar

1. `cargo test -p agente-ambulancia`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/ambulancia/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
