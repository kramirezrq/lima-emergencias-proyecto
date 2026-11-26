# E3 · Policía e Infraestructura: rutas policiales sobre una red vial que cambia

Informe técnico del equipo E3 · ADA 2026-2, Universidad ESAN · Proyecto Lima emergencias

## 1. Problema

En una emergencia las calles cambian mientras las unidades ya están en camino: una autoridad cierra una avenida, la reabre más tarde, o una inundación la vuelve lenta. E3 responde dos preguntas. Primera: ¿cuál es, en cada instante, el estado de cada calle y su tiempo de recorrido? Segunda: ¿cómo llega una patrulla a su incidente por el camino más rápido sin pisar una calle cerrada, incluso si el cierre ocurre a mitad del viaje? La regla del dominio es asimétrica: policía y serenazgo respetan los cierres; ambulancias y bomberos están exceptuados.

## 2. Responsabilidades y arquitectura

**Infraestructura** es dueña del estado de las calles. Convierte cada `OrdenCierre` en `CalleCerrada`, reabre sola la calle cuando vence la duración (`CalleReabierta`) y mantiene los pesos. **Policía** conduce las patrullas: recibe `IncidenteReportado` y `UnidadAsignada`, planifica con A*, se desvía ante `CalleCerrada` o `CalleReabierta` y publica `UnidadEn` en cada tick.

Los dos son máquinas de estado que implementan el trait `Agente` del núcleo (`manejar` y `al_tick`); Policía implementa además el puerto `PlanificadorDeRuta`. No se llaman entre sí: lo único que comparten son eventos. Policía arma su propia vista de las calles (`Transito`) con lo que Infraestructura publica. Por eso el mismo código corre sin cambios en el simulador síncrono y en el ejecutor `tokio` del Hito 4, donde cada agente es una tarea con su bandeja `mpsc`; al tener cada agente un único dueño de su estado no hacen falta candados.

## 3. Representación del grafo y uso de StableGraph

El mapa real tiene 4 819 nodos y 6 619 aristas no dirigidas; el peso base de una arista es su tiempo de recorrido, `largo_m / velocidad`.

Infraestructura usa `petgraph::stable_graph::StableUnGraph<NodoId, Calle>`. Cada `Calle` guarda el peso base, un factor de recargo por causa (tráfico, inundación) y el cierre vigente. **Cerrar no borra la arista**: le asigna un `Cierre` con emisor, motivo y vencimiento. Así el índice de cada arista es el mismo durante toda la simulación, no se pierde ningún dato y reabrir es quitar el `Cierre`. El peso vigente es `base × tráfico × inundación`; el peso base es privado y ninguna operación lo modifica, de modo que al quitar los recargos la calle vuelve exactamente a su valor original. Solo se aceptan factores mayores o iguales que 1.

Policía usa una lista de adyacencia propia (`GrafoDeCalles`), armada una vez en O(V + E), y lleva aparte el conjunto de calles cerradas y los recargos.

## 4. Algoritmo A*

A* propio con montículo binario y descarte perezoso de entradas viejas. El costo acumulado `g` es tiempo en segundos; una arista cerrada no se relaja nunca.

La heurística es `h(n) = k · d(n, meta)`, donde `d` es la distancia en línea recta (haversine) y `k` es el mínimo de `peso base / d(u, v)` sobre todas las aristas del mapa. Con esa definición, para toda arista `h(u) − h(v) ≤ k · d(u, v) ≤ peso(u, v)`: la heurística es consistente y, por tanto, admisible, así que A* devuelve la ruta óptima. No se usó `1 / velocidad máxima` como escala porque en el mapa de ejemplo hay aristas más cortas que la línea recta entre sus extremos (380 m de calle contra 380,5 m de línea recta) y la heurística habría sobreestimado. Como los recargos solo suben los pesos, `k` sigue siendo válida cuando cambian y no hay que recalcularla.

Si el destino queda aislado, la lista abierta se vacía y la función devuelve el error tipado `SinCamino`. Termina siempre: un nodo solo vuelve a la lista cuando su costo baja.

**Cambio de ruta en marcha.** Ante un cierre, la patrulla termina el tramo que recorre si sigue abierto y replanifica desde el nodo siguiente; si se cerró justo ese tramo, vuelve al nodo anterior. Sin camino, conserva la misión, espera y reintenta con cada reapertura.

## 5. Complejidad

| Operación | Tiempo | Espacio |
|---|---|---|
| Armar el grafo y la escala `k` | O(V + E) | O(V + E) |
| A* (una consulta) | O((V + E) log V) | O(V + E) |
| Cerrar, reabrir o recargar una calle | O(log E) | O(1) |
| Reabrir lo vencido (por tick) | O(E) | O(1) |
| Replanificar tras un cambio, con P patrullas en misión | O(P · (V + E) log V) | O(V + E) |
| Posición de una patrulla (por tick), ruta de r tramos | O(r) | O(1) |

## 6. Pruebas y resultados

Resultados obtenidos el 17 de noviembre de 2026 con `cargo test --workspace` y `cargo run --release -p agente-policia --example medir` (Windows 11, Rust 1.99).

- **67 pruebas de E3, 67 aprobadas** (28 de Infraestructura y 39 de Policía); el workspace completo da 142 aprobadas y 0 fallidas. `cargo clippy` y `cargo fmt --check` sin avisos en los dos crates.
- **Mutación:** si Policía ignora los cierres, fallan 16 pruebas, entre ellas las dos propiedades de rutas. Si se pierde una asignación que llega antes de su incidente, se aceptan eventos de calle atrasados o se relaja la auditoría, fallan otras 5. Las pruebas no pasan por vacío.
- **Recuperación (Hito 5):** con el log cortado en cualquier punto (1 000 casos), una Infraestructura recuperada publica los mismos cierres y reaperturas que la original, sin duplicar ninguno; Policía retoma igual reproduciendo el log.
- **Propiedades (`proptest`, 1 000 casos cada una, 6 propiedades):** 0 rutas policiales con arista cerrada sobre mapas al azar con recargos de peso al azar, con el mismo costo que `petgraph::algo::astar`; aplicar un log de cierres y reaperturas una o varias veces da el mismo estado; 0 calles cerradas pendientes en la ruta de la patrulla con los dos agentes conectados por eventos; índices, extremos y peso base del `StableGraph` intactos tras secuencias de hasta 60 operaciones; ambulancias y bomberos llegan con el costo de la red sin cierres.
- **Oráculo en el mapa real:** mismo costo que `petgraph` en 100 de 100 pares, y en otros 100 con 600 cierres y 600 recargos al azar.
- **Escenarios dorados:** 4 de 4 cumplidos con los agentes reales (2 propios y 2 del profesor), con registros idénticos en el simulador y en el ejecutor `tokio`, incluso con bandeja de tamaño 1.
- **Destino aislado:** la patrulla espera 496 ticks seguidos sin colgarse ni declararse averiada y llega tras la reapertura; la ambulancia llega igual.
- **Concurrencia:** 400 órdenes desde 8 tareas `tokio` sobre 20 aristas (3 inexistentes) producen exactamente 17 `CalleCerrada`, una por calle. Una hora simulada con 3 patrullas, 120 órdenes y 40 incidentes termina en el ejecutor `tokio` con el mismo registro que el simulador y 2 163 `UnidadEn` (3 por tick).
- **Orden de llegada:** una asignación que llega antes que su incidente se cumple al llegar el incidente; un `CalleCerrada` o `CalleReabierta` con `t` anterior al último aplicado a esa calle se descarta; la auditoría rechaza cierres duplicados y cierres tras una reapertura sin orden nueva.

Mediciones sobre el mapa real, 1 000 consultas con origen y destino al azar (semilla fija):

| Calles cerradas | Con ruta | Inalcanzables | Rutas con calle cerrada | Nodos expandidos: A* / Dijkstra | Tiempo por consulta: A* / Dijkstra |
|---|---|---|---|---|---|
| 0 | 1 000 | 0 | 0 | 1 043 / 2 417 (−56,9 %) | 182 µs / 264 µs |
| 331 (5 %) | 984 | 16 | 0 | 1 079 / 2 354 (−54,2 %) | 196 µs / 306 µs |
| 662 (10 %) | 923 | 77 | 0 | 1 074 / 2 138 (−49,8 %) | 212 µs / 293 µs |

Los nodos expandidos son deterministas; los tiempos son de una corrida y varían unos pocos µs entre corridas. Armar el grafo toma entre 1,0 y 1,2 ms. El costo total de las rutas de A* y de Dijkstra es idéntico en las tres filas. En el escenario de demostración el cierre de la arista 8 alarga el viaje de la patrulla de 68,4 s a 127,8 s (59,4 s más) por el rodeo de Benavides.

## 7. Límites

Los contratos no tienen un evento para publicar cambios de peso ni para avisar un destino inalcanzable (Policía expone el dato con `Policia::sin_acceso()`, pero no lo publica): los pesos por tráfico e inundación están implementados y probados en ambos agentes, pero no viajan entre ellos en una corrida integrada. La replicación del Hito 5 depende de E7, cuyo crate está vacío y hoy no escucha los eventos de calles. E3 deja el estado reconstruible a partir del log, con una condición: el log debe incluir `OrdenCierre`, porque `CalleCerrada` no trae la duración del cierre. Detalle en `INTEGRACION.md`. Detalle y propuestas en `SOLICITUDES-AL-PROFESOR.md`.
