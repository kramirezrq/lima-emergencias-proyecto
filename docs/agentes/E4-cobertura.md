# E4 · Cobertura

Crate: `agentes/cobertura` (`agente-cobertura`). Puerto: CoberturaPreventiva.

## Qué hace

Decide dónde ubicar las unidades preventivamente para que ninguna zona quede a más del tiempo máximo de respuesta de la doctrina.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `Cobertura` | `{"ev":"Cobertura","puntos":[1],"zonas_cubiertas":1,"tmax_s":600.0}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- tiempo_max_respuesta_s

## Algoritmo

Aproximación greedy de set cover sobre las zonas del mapa. Se compara con fuerza bruta en instancias de hasta 15 zonas. Garantía: tamaño ≤ (ln n + 1)·óptimo.

## Entrada y salida de ejemplo

Entrada:

```text
{"zonas":40,"tmax_s":600}  // zonas del mapa y tiempo máximo de la doctrina
```

Salida:

```text
{"ev":"Cobertura","puntos":[12,88,140,203,311,402],"zonas_cubiertas":40,"tmax_s":600.0}
```

## Criterios de aceptación

- `zonas_cubiertas` igual a las zonas del mapa.
- En instancias de ≤ 15 zonas, puntos ≤ (ln n + 1)·óptimo de fuerza bruta.
- El resultado es el mismo con la misma semilla.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, el mapa.
- Falsos para probar solo: —

## Hitos

| Semana | Entrega |
|---|---|
| 10 | Cobertura aproximada |
| Clase nueva | Agente en `tokio` con canales |

## Fuera de alcance

Atender incidentes (lo hace Serenazgo).

## Sustento

Los sectores de patrullaje se comparten con la PNP (Ley 31297, arts. 13 a 16).

## Cómo empezar

1. `cargo test -p agente-cobertura`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/cobertura/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
