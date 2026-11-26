# E2 · Bomberos

Crate: `agentes/bomberos` (`agente-bomberos`). Puerto: PlanificadorDeRuta.

## Qué hace

Cada máquina, escalera o unidad de rescate es un agente. Un incendio puede exigir varias unidades; si no alcanzan, el agente publica el déficit en vez de quedarse callado.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `CalleCerrada` | `{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}` |
| `CalleReabierta` | `{"ev":"CalleReabierta","arista":1}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `UnidadAveriada` | `{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}` |
| `Deficit` | `{"ev":"Deficit","incidente":"INC-1","tipo":"bomberos","pedidas":4,"asignadas":3,"faltan":1}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- codigos_incendio
- incidentes.fuga_gas / rescate .demanda
- reglas.indisponibilidad_base_flota

## Algoritmo

A* propio (igual que E1) y reparto de la demanda multi-unidad por tipo de incidente. La indisponibilidad base (30 %) se modela con la semilla del escenario, nunca con aleatoriedad sin semilla.

## Entrada y salida de ejemplo

Entrada:

```text
{"ev":"UnidadAsignada","t":20.0,"unidad":"BOM-01","incidente":"INC-021","tipo":"incendio","codigo_incendio":2}
```

Salida:

```text
{"ev":"Deficit","t":20.0,"incidente":"INC-021","tipo":"bomberos","pedidas":4,"asignadas":3,"faltan":1}
```

## Criterios de aceptación

- El déficit se emite una sola vez por incidente.
- Ninguna unidad aparece en dos incidentes.
- Los bomberos están exceptuados de los cierres (igual que las ambulancias, ver `E3-infraestructura.md`): su ruta puede pasar por aristas cerradas y no se desvía por ellas.
- Con indisponibilidad del 30 % queda disponible cerca del 70 % de la flota.
- Incidente que pide 4 con 3 libres produce `Deficit{faltan: 1}`.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, E3 (cierres), E5 (asignación).
- Falsos para probar solo: — (inyecta `UnidadAsignada` desde el escenario)

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Bomberos con A* |
| 9 | Demandas por tipo |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Reasigna si una unidad se avería |

## Fuera de alcance

Decidir cuántas unidades corresponden (lo fija la doctrina que aplica E5).

## Sustento

Cantidades por código de incendio: supuesto de diseño. Referencias de prensa: código 3 en Surco con 16 o más unidades.

## Cómo empezar

1. `cargo test -p agente-bomberos`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/bomberos/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
