# E3 · Policía e Infraestructura: leer antes de escribir

Cuatro ejercicios cortos (unos 15 minutos) para entender E3 antes de tocar el código. Cada uno trae su respuesta y el comando que la comprueba.

## Mapa de los dos crates

| Crate | Archivo | Qué hace |
|---|---|---|
| `agentes/infraestructura` | `lib.rs` | `impl Agente`: `OrdenCierre` → `CalleCerrada`; en `al_tick` reabre lo vencido → `CalleReabierta` |
| | `red_vial.rs`, `calle.rs` | `StableGraph` con una `Calle` por arista: peso base, recargos y cierre vigente |
| | `circulacion.rs` | Quién pasa por una calle cerrada (ambulancias y bomberos sí) |
| | `auditoria.rs`, `replica.rs`, `aviso.rs` | Cierre sin orden = error; estado reconstruido desde el log; latencia por emisor |
| `agentes/policia` | `lib.rs` | `impl Agente`: guarda incidentes, recibe asignaciones y cambios de calles |
| | `astar.rs`, `calles.rs` | A* propio y el grafo de calles con su heurística |
| | `transito.rs` | Lo que Policía sabe de las calles, solo por eventos; puerto `PlanificadorDeRuta` |
| | `novedades.rs` | Aplica `CalleCerrada` y `CalleReabierta`: ignora repetidos y descarta los atrasados por `t` |
| | `patrulla.rs`, `desvio.rs`, `viaje.rs` | Misión, cambio de ruta en marcha y posición en cada tick |

El mapa de ejemplo es una grilla de 3 × 4 nodos. PAT-01 parte del nodo 9 y el robo ocurre en el nodo 11 (Hospital sur), al que solo entran dos calles: la arista 8 (10–11) y la arista 16 (7–11).

```text
 8 ──6── 9 ──7── 10 ──8── 11      fila norte (El Polo, Velasco Astete, Hospital sur)
 │       │        │        │      aristas verticales: 13, 14, 15, 16
 4 ──3── 5 ──4──  6 ──5──  7      fila central (Caminos del Inca, Benavides)
```

## 1. Predecir

Abre `agentes/policia/escenarios/patrulla_rodea_cierre_y_reapertura.json`. A los 15 s PAT-01 recibe la asignación y a los 20 s llega una `OrdenCierre` de la arista 8 por 60 s. La patrulla va a 40 km/h y cada cuadra horizontal mide 380 m (34,2 s).

**Pregunta.** ¿Qué pasa con la ruta de la patrulla cuando se cierra una arista que forma parte de su camino? ¿Por qué nodos pasa y a qué hora llega?

**Respuesta.** La ruta original es 9 → 10 → 11 (aristas 7 y 8, 68,4 s). A los 20 s la patrulla va por la arista 7, que sigue abierta: `Patrulla::ancla` (en `patrulla.rs`) la deja terminar ese tramo y fija el desvío en el nodo 10, al que llega a los 49,2 s. Desde ahí `ruta_minima` busca sin la arista 8 y devuelve 10 → 6 → 7 → 11 (aristas 15, 5 y 16, 93,6 s). Pasa por los nodos 9, 10, 6, 7 y 11 y llega a los 142,8 s; el primer `UnidadEn` con `nodo: 11, restante_m: 0.0` sale en el tick de los 145 s. La reapertura de los 80 s no cambia nada: ya va por Benavides y volver no es más rápido.

```powershell
cargo run -p agente-policia --example demo
cargo test -p agente-policia --test escenarios la_patrulla_rodea
```

## 2. Trazar

**Pregunta.** ¿Qué eventos se producen, y en qué orden, desde que llega la orden de cierre hasta que la patrulla tiene una ruta alterna?

**Respuesta.** Tres pasos, todos en t = 20 s:

1. El simulador entrega `OrdenCierre{arista: 8, duracion_s: 60, emisor: MML}`. Solo lo escucha Infraestructura (`escucha` en `infraestructura/src/lib.rs`).
2. `Infraestructura::ordenar_cierre` valida la duración, marca la `Calle` como cerrada con vencimiento a los 80 s (`RedVial::cerrar`) y devuelve `CalleCerrada{arista: 8, emisor: MML, latencia_s: 45, confiabilidad: 0.9}`. El simulador le pone `t` y `origen`.
3. Policía recibe `CalleCerrada`: `Policia::novedad_de_calle` (en `novedades.rs`) comprueba que no sea un evento atrasado, `Transito::cerrar` anota la arista y, como es un cambio nuevo, `Patrulla::al_cambiar_calles` ve que a la patrulla le falta recorrer esa arista y llama a `planificar`, que corre el A*.

Policía no publica nada en ese momento: su siguiente salida es el `UnidadEn` del tick. Entre los dos agentes no hay ninguna llamada directa, solo el evento.

```powershell
cargo run -p agente-policia --example traza
```

En la traza (`TRAZA-patrulla_rodea_cierre_y_reapertura.txt`) son las líneas `recibe OrdenCierre`, `calle marcada como cerrada: publica CalleCerrada`, `recibe CalleCerrada: revisa las rutas` y `ruta calculada con A* ... nodos=[10, 6, 7, 11]`.

## 3. Romper

**Pregunta.** ¿Qué sucede si se cierra la única calle que permite llegar al destino? En `cierre_aisla_destino_y_patrulla_espera.json` se cierran las aristas 8 y 16 antes de asignar la patrulla.

**Respuesta.** El A* agota la lista abierta sin alcanzar la meta y `ruta_minima` devuelve `Err(ErrorDeRuta::SinCamino(9, 11))`. No hay bucle: cada nodo entra a la lista solo cuando mejora su costo, y eso pasa un número finito de veces. `Patrulla::planificar` marca `sin_acceso`, conserva la misión y la patrulla se queda en el nodo 9 reportando `UnidadEn{nodo: 9, restante_m: 760.0}` en cada tick (760 m es lo que faltaría sin el cierre). No publica `UnidadAveriada`: no está averiada. La arista 8 se reabre sola a los 105 s; con ese `CalleReabierta` Policía vuelve a planificar y la patrulla llega a los 173,4 s. La arista 16 sigue cerrada.

Si el aislamiento ocurre con la patrulla ya en camino, termina la calle abierta que recorre y espera en el nodo siguiente (`cargo test -p agente-policia --test orden_de_eventos si_el_destino_queda_aislado`). El dato «sin acceso» se puede consultar con `Policia::sin_acceso()`, pero no se publica: falta el evento (A3 en las solicitudes).

Una ambulancia en la misma situación llega igual: `RedVial::transitable_para(arista, TipoUnidad::Ambulancia)` deja pasar por las calles cerradas (`circulacion.rs`). Se ve en el escenario del profesor `destino_inalcanzable`.

```powershell
cargo run -p agente-policia --example demo -- romper
cargo test -p agente-policia --test escenarios la_ambulancia_llega
cargo test -p agente-infraestructura --test criterios cerrar_la_unica_calle
```

## 4. Modificar

**Pregunta.** ¿Qué habría que cambiar para que una inundación suba el peso de una calle sin perder su peso original?

**Respuesta.** En Infraestructura ya está resuelto. `Calle` guarda `base_s` (privado y sin ningún método que lo modifique) y un factor por causa; `peso_s()` es `base_s × trafico × inundacion`. `RedVial::ajustar_peso(arista, CausaDePeso::Inundacion, 2.0)` solo cambia el factor; con `1.0` la calle vuelve exactamente a su base. Solo se aceptan factores mayores o iguales que 1.

Lo que falta está fuera de E3: los contratos no tienen un evento para publicar el cambio. Con ese evento (propuesta `PesoActualizado` en `SOLICITUDES-AL-PROFESOR.md`) el cambio son dos líneas:

1. Infraestructura lo publica después de `ajustar_peso`.
2. Policía lo agrega a `escucha` y en `manejar` llama a `Policia::ajustar_peso(arista, factor, ctx)`, que ya existe y vuelve a planificar a las patrullas en misión.

La heurística de A* no se toca: se calcula con los pesos base y, como los pesos solo suben, sigue sin sobreestimar.

```powershell
cargo test -p agente-infraestructura --test criterios trafico_e_inundacion
cargo test -p agente-policia --test criterios un_recargo_de_peso
```
