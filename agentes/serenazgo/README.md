# Serenazgo — base del hito 1

`Serenazgo::con_flota(territorio, unidades)` recibe una flota declarada y un
`Territorio` con nombre de distrito y nodos autorizados. El constructor por
defecto no inventa flota ni fronteras. Las seis zonas del mapa grande no definen
el distrito de todos sus cruces: el llamador debe proporcionar ese dato.

`RutasDelDistrito` implementa `PlanificadorDeRuta`. A* es propio; `petgraph` sólo
es dependencia de pruebas. El grafo es no dirigido, excluye calles cerradas y
nodos fuera del territorio. La heurística usa distancia entre coordenadas por
el mínimo costo/distancia de sus aristas. Por desigualdad triangular nunca
sobrestima; con coordenadas no válidas degenera a cero. No supone que las
coordenadas sintéticas sean metros ni que todas las calles tengan igual velocidad.

Cada riña se notifica una vez a PNP y reserva la patrulla local libre más cercana,
con desempate por identificador. La reserva publica `PatrullaAsignada` pero,
si la doctrina requiere aprobación, no mueve la unidad. `UnidadAsignada` se
interpreta como orden ya validada por el despacho; el agente no valida ni firma
planes que no figuran entre sus suscripciones. Sin aprobación requerida, la
riña inicia el recorrido directamente. Otros incidentes requieren orden explícita.

El GPS usa el reloj virtual del simulador. `nodo` es el último cruce completado;
`restante_m` es la longitud restante de la ruta. Cerrar una calle recalcula desde
ese cruce, no desde una ubicación interpolada. Sin camino la patrulla queda
reservada y detenida; reabrir puede reanudarla. No se inventa una avería por
falta de camino. Una llegada no libera automáticamente la reserva: falta el
protocolo de fin de atención, que se integrará con despacho.

Alcance verificado de H1: suscripciones, subgrafo, comparación de 100 pares con
`petgraph::algo::astar` y Dijkstra, cierres/reaperturas, reloj virtual, escenario
de riña del profesor y reserva sin doble asignación. La flota y la frontera de
las pruebas son sintéticas. No acredita el reparto territorial del mapa real.

La base H1 se amplía en H2 con `finalizar_atencion(unidad, incidente)`: sólo
acepta la pareja reservada tras la llegada, conserva idempotencia y permite
reservar la patrulla para otro incidente. Llegar por GPS no implica terminar
la atención. El controlador confirma el fin tanto aquí como en Cobertura,
sin inventar un evento de fin que no figura en contratos. Una riña ya finalizada
no reabre por una copia atrasada de su reporte u orden.

La cobertura aproximada H3 vive en el agente Cobertura y se coordina por los
eventos de reserva y GPS existentes. Pendiente por hito: adaptador de canales en H4; solicitud y validación de cruces con
E7 en H5. `CruceAcordado` se escucha pero no amplía territorio en esta base:
una afirmación aislada no basta para ejecutar un cruce autorizado.

Prueba: `cargo test -p agente-serenazgo --locked`.

## Reserva provisional y decisión del despacho (R2)

La preselección por cercanía no es una orden firme. Una UnidadAsignada válida
puede sustituir esa sugerencia y descarta las demás preselecciones del mismo
incidente que no fueron confirmadas. No desplaza una unidad que ya ejecuta
otra asignación. La ruta se valida antes de descartar nada. Los avisos
PatrullaAsignada siguen siendo idempotentes; la autoridad es la orden de E5,
no la elección local inicial. Faltan cancelación global/invalidación H5.
