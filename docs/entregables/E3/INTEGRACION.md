# E3 · Especificación de integración con otros equipos

Qué necesita E3 de E7, E5, E8, E1 y E2, qué les entrega y cómo lo probamos juntos. Todo se apoya en los contratos actuales (`contratos/src/evento.rs`). Lo que requiere un contrato nuevo se marca **«pide al profesor»** y está en `SOLICITUDES-AL-PROFESOR.md`.

Estado al 2026-11-17:
- Los crates de E1, E2, E5, E7 y E8 son plantillas vacías.
- E3 corre con sus dos agentes reales y, donde hace falta, con **dobles de prueba** (`agentes/policia/tests/comun/dobles.rs`), que no reemplazan a esos equipos.

## 1. E7 · Replicación de los cambios de calles (Hito 5)

### Qué publica E3

| Evento | Quién | Campos | Cuándo |
|---|---|---|---|
| `CalleCerrada` | Infraestructura | `arista`, `motivo`, `emisor`, `latencia_s`, `confiabilidad` | En el mismo instante de una `OrdenCierre` válida sobre una calle abierta. Una sola vez por cierre. |
| `CalleReabierta` | Infraestructura | `arista` | En el primer tick con `t ≥ t_orden + duracion_s`. Una sola vez. |
| `UnidadEn` | Policía | `unidad`, `nodo`, `restante_m` | Un mensaje por patrulla en cada tick. |
| `UnidadAveriada` | Policía | `unidad`, `causa` | Una vez, solo con falla inyectada. |

### Qué debe recibir y replicar E7

**Hallazgo:** `CalleCerrada` no trae la duración del cierre. Una réplica que solo guarda `CalleCerrada` y `CalleReabierta` sabe qué calles están cerradas, pero no cuándo reabrirlas: si cae la central, ninguna se reabre. Lo comprueba `agentes/infraestructura/tests/recuperacion.rs :: sin_las_ordenes_en_el_log_la_replica_no_sabe_cuando_reabrir`.

Por eso el log replicado debe incluir, como `Mensaje` completo (con `t` y `origen`) y en el orden en que los publicó el bus:

1. `OrdenCierre` (la genera el simulador; trae `duracion_s` y su `t`).
2. `CalleCerrada`.
3. `CalleReabierta`.
4. `IncidenteReportado` y `UnidadAsignada` (ya los escucha E7), para que Policía también pueda retomar.

Hoy la `escucha` de `agentes/consenso` incluye `IncidenteReportado`, `UnidadAveriada`, `PlanAprobado` y `SolicitudCruce`. **No incluye** `OrdenCierre`, `CalleCerrada` ni `CalleReabierta`. El documento del curso dice que E7 escucha «todos los eventos, para replicarlos». Hay que agregarlos (B11 y B12, pide al profesor).

### Qué deja listo E3

| Pieza | Qué hace | Prueba |
|---|---|---|
| `RedVial::desde_registro(mapa, log)` | Reconstruye calles cerradas y vencimientos desde el log | `recuperacion.rs` (3 pruebas, una de 1 000 casos) |
| `Infraestructura::recuperar(mapa, log)` | Agente que sigue donde quedó la central: reabre a la misma hora y no repite ningún `CalleCerrada`. Si el log se cortó entre una `OrdenCierre` y su `CalleCerrada`, vuelve a ejecutar la orden y publica el cierre en el primer tick. | `la_infraestructura_recuperada_continua_igual_que_la_original` (1 000 casos, con corte al azar) |
| Policía reproducida con el log | Con los mensajes y su `t`, una patrulla nueva retoma igual (misma ruta, mismas posiciones) | `policia/tests/recuperacion.rs` |
| Aplicación idempotente | Un evento entregado dos veces no cambia nada | `replicas.rs :: aplicar_un_log_es_idempotente` (1 000 casos) |
| Eventos atrasados | Policía descarta un `CalleCerrada` o `CalleReabierta` con `t` anterior al último aplicado | `orden_de_eventos.rs` |

### Qué hay que acordar con E7

| # | Acuerdo | Propuesta de E3 |
|---|---|---|
| R1 | Qué eventos replica | Los cuatro grupos anteriores, como `Mensaje` completo |
| R2 | Orden | Orden total del log de Raft, igual al orden causal del bus. E3 tolera repeticiones y eventos atrasados. |
| R3 | Corte en medio de un instante | Cada mensaje es una entrada aparte. E3 ya tolera un corte entre `OrdenCierre` y `CalleCerrada`. |
| R4 | Quién reinicia los agentes de E3 tras la caída | El núcleo o el ejecutor construye `Infraestructura::recuperar(mapa, log_confirmado)` y reproduce el log en `Policia`. E7 no puede importar crates de E3, porque el README prohíbe que un agente importe a otro (B13, pide al profesor). |
| R5 | Cómo se verifica que las réplicas coinciden | No hay un evento de confirmación en los contratos (`EntradaConfirmada` es interno de E7). Cada réplica arma `RedVial::desde_registro` con su log y se comparan sus `instantanea()` (E7 puede usar `agente-infraestructura` como dependencia de pruebas). |

### Pruebas que debemos correr juntos

| # | Prueba | Resultado esperado |
|---|---|---|
| PI-E7-1 | `int_cae_la_central_durante_un_cierre` con el E7 real (cae el líder a los 50 s, el cierre de la arista 8 vence a los 80 s) | Un solo `CalleCerrada`, un solo `CalleReabierta` antes de los 81 s, y la patrulla llega antes de los 146 s |
| PI-E7-2 | Partición 3–2 durante un cierre (mismo esquema que `particion_3_2`) | La minoría no confirma; al reunirse, todas las réplicas con la misma `instantanea()` |
| PI-E7-3 | Cinco réplicas reciben el log de `patrulla_rodea_cierre_y_reapertura` | Las cinco `instantanea()` son iguales a la de la central |
| PI-E7-4 | Reentrega del log tras un cambio de líder | Ningún `CalleCerrada` duplicado (`auditar` en `Ok`) |

## 2. E5 y E8 · Asignación de patrullas

### Qué necesita recibir Policía

| Evento | De quién | Campos que usa Policía | Campos que ignora |
|---|---|---|---|
| `IncidenteReportado` | E8 (Admisión) o simulador | `id`, `nodo` (destino de la patrulla) | Los demás (solo los registra en la traza) |
| `UnidadAsignada` | E5, después del `PlanAprobado` de E8; E7 al reasignar | `unidad` (un `PAT-NN` de tipo `policia` en `unidades`), `incidente` (el `id` de un `IncidenteReportado`) | `plan_id`, `destino`, `tipo_ambulancia` |

E5 y E8 no tienen que mandar el destino ni la ruta de la patrulla: el destino es el nodo del incidente y la ruta la calcula Policía.

### Qué publica Policía para E5 y E8

- `UnidadEn` de **todas** las patrullas en cada tick desde t = 0, con o sin misión. Así E5 sabe dónde está cada una.
- `UnidadAveriada` solo con una falla inyectada.

### Comportamiento esperado de Policía (ya probado)

| Situación | Comportamiento | Prueba |
|---|---|---|
| Asignación normal | Calcula la ruta con A\* sin calles cerradas y sale | `criterios.rs :: la_patrulla_asignada_llega_a_tiempo_...` |
| Asignación antes de su `IncidenteReportado` | Queda en espera y sale cuando llega el incidente | `orden_de_eventos.rs` |
| Asignación repetida | No cambia nada | `criterios.rs :: los_eventos_repetidos_...` |
| Reasignación a otro incidente (E5 o E7) | Abandona la misión anterior y va al nuevo destino | `orden_de_eventos.rs :: si_la_reasignan_...` |
| Unidad que no es patrulla | La ignora (es de E1, E2 o E4) | `criterios.rs :: lo_que_no_le_corresponde_...` |
| Destino sin camino abierto | Conserva la misión, espera y reintenta con cada reapertura; no se declara averiada | `criterios.rs`, `orden_de_eventos.rs` |
| Patrulla averiada | No acepta misiones | `criterios.rs :: la_averia_programada_...` |

### Puntos a acordar

| # | Tema | Situación | Quién decide |
|---|---|---|---|
| D-1 | `PlanInvalidado` | E5 dice que «libera las unidades», pero Policía no escucha `PlanInvalidado` (su `escucha` la fija el profesor) y no existe un evento para liberar una unidad. Hoy una patrulla sigue su misión hasta que E5 la reasigna. | Profesor (B14) |
| D-2 | Reaperturas | E5 y E8 escuchan `CalleCerrada` pero **no** `CalleReabierta`: el mapa de Águila y el plan de E5 verían la calle cerrada para siempre. | Profesor, E5 y E8 (B15) |
| D-3 | Destino inalcanzable | E5 no se entera de que una patrulla no puede llegar | Profesor (A3) |

### Escenario conjunto

`agentes/policia/escenarios/integracion/int_despacho_asigna_patrulla_y_rodea_cierre.json` (pide `despachador` y `comandante`). Un robo en el nodo 11 a los 10 s y el cierre de la arista 8 a los 40 s. Esperado:
- un `PlanPropuesto`;
- una sola `UnidadAsignada` de PAT-01;
- un `CalleCerrada` y un `CalleReabierta`;
- PAT-01 en el nodo 11 con 0 m restantes antes de los 300 s;
- ninguna avería.

**Hoy:** la parte de E3 se cumple (con un doble de prueba que asigna sin plan); `PlanPropuesto` no aparece porque no existe el E5 real.

## 3. E1 y E2 · Excepción de los cierres

### Qué dicen los contratos

- E1 y E2 escuchan `UnidadAsignada`, `CalleCerrada` y `CalleReabierta`, y publican `UnidadEn` y `UnidadAveriada`.
- Criterio de E1: «Una calle cerrada no la desvía: la ambulancia está exceptuada de los cierres y pasa siempre».
- Criterio de E2 (rama `profesor/canales-tokio`): «Los bomberos están exceptuados de los cierres».

E1 y E2 no pueden importar `agente-infraestructura` (regla del README), así que cada uno implementa la excepción en su propio A\*. La regla de E3, como referencia, es `agente_infraestructura::exceptuada`.

### Qué valida cada equipo

| Equipo | Debe comprobar |
|---|---|
| E1 | Con cualquier conjunto de calles cerradas, el costo de su ruta es el de la red **sin** cierres (propiedad sugerida: 1 000 casos); llega en t ≤ costo + 1 tick; recibir `CalleCerrada` no cambia su ruta. |
| E2 | Lo mismo para cada unidad de bomberos. |
| E3 | `CalleCerrada` sale una sola vez con todos sus campos; la patrulla, en el mismo escenario, sí se desvía. |

### Escenario conjunto

`int_accidente_exceptuadas_cruzan_cierre.json` (pide `ambulancia` y `bomberos`). PAT-01, AMB-01 y BOM-01 parten del nodo 9; la arista 8 (10–11) se cierra a los 5 s sin plazo; un accidente en el nodo 11 a los 10 s; las tres unidades se asignan a los 10 s.

| Unidad | Ruta | Distancia | Tiempo a 40 km/h | Llegada | Esperado |
|---|---|---|---|---|---|
| AMB-01, BOM-01 | 9 → 10 → 11, por la calle cerrada | 760 m | 68,4 s | 78,4 s | `UnidadEn` en el nodo 11 antes de los 81 s |
| PAT-01 | 9 → 10 → 6 → 7 → 11, rodeo | 1 420 m | 127,8 s | 137,8 s | No está en el nodo 11 antes de los 135 s, y sí antes de los 141 s |

Supuesto: E1 y E2 recorren cada calle a su `vel_kmh` (el criterio de E1 dice «largo/velocidad»). E2 debe confirmarlo.

**Hoy:** la parte de E3 se cumple. AMB-01 llega con el doble de prueba, que no es E1. BOM-01 no tiene agente, así que su esperado falla hasta que exista E2.

## 4. Los siete puntos de la demostración de integración

| # | Qué se demuestra | Dónde | ¿Se puede ejecutar hoy? |
|---|---|---|---|
| 1 | La patrulla recibe su asignación y calcula su ruta | `patrulla_rodea_cierre_y_reapertura` | **Sí** (asignación como entrada del escenario). Con E5 y E8 reales: `int_despacho_...` |
| 2 | Una calle se cierra con la patrulla en camino | `patrulla_rodea_cierre_y_reapertura` (cierre a los 20 s) | **Sí** |
| 3 | Infraestructura publica el cierre | Mismo escenario | **Sí** |
| 4 | Los demás agentes reciben el cambio mediante la replicación | `int_cae_la_central_durante_un_cierre` + E7 | **No.** Hoy solo se prueban las piezas de E3 (`recuperacion.rs`); el simulador ignora la caída del líder. |
| 5 | Policía calcula una ruta alternativa | `patrulla_rodea_cierre_y_reapertura` | **Sí** |
| 6 | Una ambulancia o un bombero pasa por la calle cerrada | `int_accidente_exceptuadas_cruzan_cierre` | **Solo con un doble de ambulancia.** Con E1 y E2 reales, pendiente. |
| 7 | La calle se reabre y recupera su peso original | Reapertura: escenario A. Peso: `criterios.rs :: al_reabrir_la_arista_recupera_su_peso_original_...` | **Sí.** El peso no viaja en ningún evento: se verifica con una prueba, no en la traza. |

Comando para la parte de E3 de los tres escenarios de integración:

```powershell
cargo test -p agente-policia --test integracion
```
