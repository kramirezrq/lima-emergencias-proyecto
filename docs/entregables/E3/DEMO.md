# E3 · Guion de la demo de 5 minutos

## Qué es y qué no es esta demo

- **Es:** los dos agentes reales de E3 (`agente-policia` y `agente-infraestructura`) corriendo en el **simulador del núcleo** (`lima-simulador`), con el mapa de ejemplo y nuestros escenarios dorados. Se comunican solo por eventos. Las mismas corridas dan el mismo registro en el ejecutor `tokio` del Hito 4.
- **No es:** una integración con el resto del sistema. La asignación de la patrulla es una entrada del escenario (no viene de E5 ni de E8), no hay ambulancias ni bomberos reales (E1, E2), no hay réplicas (E7) y no se ve en Águila. Decirlo así en la presentación.

## Antes de empezar (fuera del tiempo)

```powershell
cargo build -p agente-policia --examples
cargo test -p agente-infraestructura -p agente-policia
```

Tener abiertos el dibujo de la grilla de `LEER-ANTES.md` y `agentes/policia/escenarios/patrulla_rodea_cierre_y_reapertura.json`.

## Orden de ejecución

| Minuto | Bloque | Qué se hace |
|---|---|---|
| 0:00–0:30 | Contexto | Qué hace cada agente y la regla: policía respeta los cierres, ambulancias y bomberos no |
| 0:30–2:30 | Escenario A | `demo` (la patrulla rodea un cierre) |
| 2:30–3:30 | Escenario B, «romper» | `demo -- romper` (se cierra la única entrada al destino) |
| 3:30–4:15 | Algoritmo | A\* y gestión de calles (textos de abajo) |
| 4:15–5:00 | Evidencia | Pruebas y límites honestos |

## Escenario A · La patrulla rodea un cierre (2 minutos)

```powershell
cargo run -p agente-policia --example demo
```

| Qué se muestra | Línea de la salida |
|---|---|
| Un robo en el Hospital sur (nodo 11) | `t = 10.0 s  INCIDENTE INC-301 (Robo) en el nodo 11` |
| La patrulla recibe su asignación y planifica 9 → 10 → 11 | `t = 15.0 s  ASIGNACIÓN: PAT-01 va al incidente INC-301` |
| Se ordena cerrar una calle de su ruta, con la patrulla ya en camino | `t = 20.0 s  ORDEN DE CIERRE de MML: arista 8 ... por 60 s` |
| Infraestructura publica el cierre | `t = 20.0 s  Infraestructura publica CalleCerrada: arista 8` |
| Policía termina la calle que recorre y, en el nodo 10, gira hacia Benavides | `t = 50.0 s  PAT-01 pasa por el nodo 10 ...` y luego los nodos 6 y 7 |
| La calle se reabre sola al vencer los 60 s | `t = 80.0 s  Infraestructura publica CalleReabierta: arista 8` |
| La patrulla llega por la ruta alterna | `t = 145.0 s  PAT-01 pasa por el nodo 11 ... le faltan 0 m` |
| Estado final del sistema | `Calles cerradas: ninguna` · `Esperados del escenario: Ok(7)` · `Auditoría de cierres: Ok(())` |

**Resultado esperado:** sin cierre el viaje dura 68,4 s; con el cierre, 127,8 s. Los dos agentes no se llaman: Policía se entera por el evento `CalleCerrada`.

Opcional, para mostrar el detalle interno (la ruta del A\* y cuántos nodos expande):

```powershell
cargo run -p agente-policia --example traza
```

## Escenario B · «Romper»: se cierra la única entrada al destino (1 minuto)

```powershell
cargo run -p agente-policia --example demo -- romper
```

| Qué se muestra | Línea de la salida |
|---|---|
| Se cierran las dos calles que entran al hospital: una por 100 s y otra sin plazo | dos `ORDEN DE CIERRE` y dos `CalleCerrada` en `t = 5.0 s` |
| La patrulla es asignada y no tiene camino: no se cuelga ni se declara averiada | `t = 25.0 s  PAT-01 ESPERA en el nodo 9 ... no hay camino abierto` |
| Vence el cierre temporal y la patrulla sale de inmediato | `t = 105.0 s  CalleReabierta: arista 8` y `t = 140.0 s  PAT-01 pasa por el nodo 10` |
| Estado final: una calle sigue cerrada y el sistema siguió funcionando | `Calles cerradas: arista 16` · `Esperados del escenario: Ok(8)` |

**Qué decir:** el destino inalcanzable se detecta, pero no se puede **avisar** a otros agentes porque no existe el evento (consulta A3 al profesor).

## Explicación del A\* (30 segundos)

- El costo de una calle es su tiempo de recorrido (`largo / velocidad`), multiplicado por los recargos de tráfico e inundación. Una calle cerrada no se usa nunca.
- La heurística es la distancia en línea recta hasta el destino por `k`, donde `k` es el mínimo de «segundos por metro de línea recta» entre todas las calles del mapa. Así nunca sobreestima (es admisible y consistente) y la ruta es la óptima.
- En el mapa real (4 819 nodos), A\* expande 56,9 % menos nodos que Dijkstra con el mismo costo de ruta.

## Explicación de la gestión de calles (30 segundos)

- Infraestructura guarda el mapa en un `StableGraph`. Cerrar una calle no la borra: le pone un cierre con emisor, motivo y vencimiento, así los índices no cambian y reabrir es quitar ese cierre.
- El peso base nunca se toca; los recargos son factores aparte. Por eso, al reabrir, la calle recupera su peso original.
- Ambulancias y bomberos están exceptuados de los cierres; policía y serenazgo no.

## Evidencia de pruebas (para la última parte)

| Qué | Comando | Resultado al 2026-11-17 |
|---|---|---|
| Todas las pruebas de E3 | `cargo test -p agente-infraestructura -p agente-policia` | 67 de 67 |
| 0 rutas policiales con calles cerradas (1 000 casos) | `cargo test -p agente-policia --test propiedades` | 2 de 2 |
| Mismos eventos en `tokio` que en el simulador | `cargo test -p agente-policia --test canales_tokio` | 3 de 3 |
| La ambulancia (doble de prueba) llega al destino aislado | `cargo test -p agente-policia --test escenarios la_ambulancia_llega` | 1 de 1 |
| Recuperación tras la caída de la central (1 000 casos) | `cargo test -p agente-infraestructura --test recuperacion` | 3 de 3 |

## Si preguntan

- **¿Está integrado con todo el sistema?** No todavía. E3 está listo y probado; faltan E1, E2, E5, E7 y E8. Lo que falta está en `INTEGRACION.md`, con tres escenarios de integración ya escritos.
- **¿Y las réplicas?** E3 sabe reconstruirse desde el log, pero E7 aún no replica, y su `escucha` actual no incluye los eventos de calles.
- **¿Se ve en Águila?** No: Águila solo reproduce escenarios con falsos y además no escucha `CalleReabierta`.
