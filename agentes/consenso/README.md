# E7 · Consenso (Raft) — avance del equipo

Crate `agente-consenso`. Documento del profesor: [`docs/agentes/E7-consenso.md`](../../docs/agentes/E7-consenso.md).

## La idea en simple

La central de emergencias no corre en una sola computadora: hay **5 réplicas** (copias). Si una se cae, las demás siguen. El problema es que las 5 tienen que estar de acuerdo en *qué pasó y en qué orden* (qué incidentes llegaron, qué unidad va a dónde). Eso es **consenso**, y **Raft** es el algoritmo que lo resuelve:

1. **Elección de líder.** Cada réplica espera un tiempo al azar (150–300 ms). Si no escucha al líder, se postula: sube el *término* (número de «mandato») y pide votos. Gana quien junta mayoría (3 de 5). Cada réplica vota una sola vez por término, así que nunca hay dos líderes en el mismo término.
2. **Replicación del log.** Todo pasa por el líder: lo anota en su *log* (lista ordenada de comandos) y lo manda a las demás. Cada 50 ms manda un *latido* para que sepan que sigue vivo.
3. **Confirmación por mayoría.** Una entrada queda *confirmada* cuando la tiene la mayoría. Solo entonces se aplica y E7 publica eventos. Como cualquier mayoría futura comparte al menos una réplica con esta, lo confirmado **nunca se pierde**.

Paper: Ongaro y Ousterhout (2014), *In Search of an Understandable Consensus Algorithm*. Animación recomendada para entenderlo: <https://thesecretlivesofdata.com/raft/>.

## Qué hace el agente en el sistema

| Escucha | Comando que replica | Publica cuando se confirma |
|---|---|---|
| `IncidenteReportado` | `RegistrarIncidente` | — |
| `UnidadAsignada` (de E5) | `Asignar` | — (no repite lo de E5) |
| `PlanAprobado` | `AprobarPlan` | — |
| `UnidadAveriada` | `MarcarAveriada` y luego `Reasignar` | `UnidadAsignada` con la unidad libre más cercana del mismo tipo |
| `SolicitudCruce` | `AcordarCruce` (si la doctrina lo permite) | `CruceAcordado` con el `termino` de la entrada |

Escucha también `UnidadAsignada`, que no está en la tabla del profesor: sin eso E7 no sabe qué unidad atendía cada incidente y no podría reasignar. Ignora los eventos que él mismo publica (`origen == "consenso"`).

Regla de cruce (`reglas.permitir_cruce_distrito`): el serenazgo cruza solo con `urgencia` y dentro de la misma provincia (Ley 31297, art. 14); PNP, bomberos y SAMU cruzan sin restricción.

## Diseño del log de eventos (entrega del Hito 1)

Cada entrada del log es `{ termino, comando }`; los índices empiezan en 1 (el 0 es «log vacío», término 0). Ver [`src/log.rs`](src/log.rs).

```text
{"cmd":"RegistrarIncidente","incidente":"INC-017","nodo":6,"distrito":"Surco"}
{"cmd":"Asignar","incidente":"INC-017","unidad":"AMB-02"}
{"cmd":"MarcarAveriada","unidad":"AMB-02"}
{"cmd":"Reasignar","incidente":"INC-017","sale":"AMB-02","entra":"AMB-05"}
{"cmd":"AcordarCruce","unidad":"SER-02","de":"Surco","a":"San Borja","incidente":"INC-031"}
{"cmd":"AprobarPlan","plan_id":3}
{"cmd":"Nada"}
```

Decisiones:

- **Se replican hechos del despacho, no mensajes de Raft.** Los RPC (`SolicitudVoto`, `Agregar`, …) viven en `src/rpc.rs` y nunca salen al bus de dominio.
- **`Nada`:** el líder nuevo agrega una entrada vacía de su término; así confirma lo que quedó pendiente de términos anteriores (Raft §8).
- **Aplicar es idempotente.** Si un comando se reintenta tras caer el líder y termina dos veces en el log, `Reasignar` y `AcordarCruce` no publican dos veces.
- **El estado se arma solo con lo confirmado** (`src/despacho.rs`): todas las réplicas aplican lo mismo en el mismo orden y llegan al mismo estado.

## Archivos

| Archivo | Qué tiene |
|---|---|
| `src/log.rs` | Comandos, entradas y reglas del log (fusionar, «al día») |
| `src/rpc.rs` | Mensajes de Raft y generador con semilla (determinista) |
| `src/nodo.rs` | Una réplica: roles, términos, elección |
| `src/replicacion.rs` | AppendEntries y confirmación por mayoría |
| `src/red.rs` | Red simulada: caídas y particiones |
| `src/cluster.rs` | Las 5 réplicas juntas, reloj de 10 ms, `proponer` con reintento |
| `src/despacho.rs` | Estado aplicado y elección del reemplazo |
| `src/cruce.rs` | Reglas de cruce de distrito |
| `src/agente.rs` | El `Agente` que va en el simulador |
| `tests/criterios.rs` | Criterios de aceptación del documento |
| `tests/escenarios_e7.rs` | Escenarios dorados del profesor |

## Cómo correrlo

```powershell
cargo test -p agente-consenso
```

> En Windows, si el repo está en una carpeta con ruta muy larga, el enlazador falla con `LNK1104`. Solución: `$env:CARGO_TARGET_DIR = "C:\t\lima"` antes de `cargo test`.

## Estado frente a los criterios

| Criterio (docs/agentes/E7-consenso.md) | Prueba | Estado |
|---|---|---|
| A lo más un líder por término en 1000 ejecuciones con semilla | `a_lo_mas_un_lider_por_termino_en_1000_ejecuciones` (con caídas, particiones y comandos al azar) | ✅ |
| Nuevo líder en menos de 2 s simulados | `nuevo_lider_en_menos_de_2_s_tras_caer_el_actual` (200 semillas) | ✅ |
| Ninguna entrada confirmada se pierde | `ninguna_entrada_confirmada_se_pierde` y `lider_cae_sin_perder_incidentes` | ✅ |
| Con partición 3–2 solo la mayoría confirma | `con_particion_3_2_solo_la_mayoria_confirma` y `particion_3_2` | ✅ |
| Un cruce sin `urgencia` no se acuerda | `cruce_de_distrito_por_urgencia` (escenario dorado) | ✅ |
| Voto dividido con timeouts iguales y se resuelve | `con_timeouts_iguales_hay_voto_dividido_y_se_resuelve` | ✅ |
| Una réplica caída que vuelve se pone al día | `una_replica_que_vuelve_se_pone_al_dia` (100 semillas) | ✅ |

## Hito 4: réplicas en tokio

Está en [`adaptadores/consenso-tokio`](../../adaptadores/consenso-tokio). Cada réplica es una tarea de `tokio` con su buzón `mpsc`, y un enrutador hace de red (caídas y particiones). La lógica es la misma `NodoRaft` de este crate, así que este crate sigue sin depender de tokio.

```powershell
cargo test -p lima-consenso-tokio
```

| Prueba (`tests/concurrencia.rs`) | Qué comprueba |
|---|---|
| `elige_un_lider_y_confirma_por_mayoria` | Hay líder en menos de 2 s y confirma 5 comandos en orden |
| `cae_el_lider_hay_otro_en_menos_de_2_s_y_no_se_pierde_nada` | 20 semillas |
| `con_particion_3_2_solo_la_mayoria_confirma` | Y la minoría se pone al día al sanar |
| `corrida_larga_sin_perdida_ni_duplicados` | 300 comandos, las 5 réplicas con el mismo log |
| `caos_con_semilla_nunca_da_dos_lideres_en_un_termino` | 30 corridas con caídas y particiones al azar |
| `da_lo_mismo_que_el_simulador` | Mismos comandos confirmados que el `Cluster` paso a paso |
| `sin_bloqueos_con_hilos_reales` | 4 hilos reales; las tareas terminan al apagar |

Las pruebas usan el reloj virtual de tokio (`start_paused`): los segundos son simulados y el resultado no depende de la velocidad de la computadora. La última usa hilos y reloj reales.

El ejecutor general de agentes (`adaptadores/canales-tokio`) lo prepara el profesor; cuando llegue, el agente `Consenso` corre ahí sin cambios, porque sigue siendo una máquina de estados.

## Informe

Borrador de «Algoritmo y complejidad»: [`informe/algoritmo-y-complejidad.md`](informe/algoritmo-y-complejidad.md).

Escenarios dorados: `cruce_de_distrito_por_urgencia` corre solo con E7. `unidad_averiada_reasigna`, `lider_cae_sin_perder_incidentes` y `particion_3_2` necesitan a E5; mientras no esté, el banco de pruebas inyecta a mano sus `UnidadAsignada` (origen `despachador-falso`).

## Pendiente

- Reemplazo por **tiempo de viaje** (A* de E1/E3) en vez de distancia en línea recta, y posición real de las unidades (`UnidadEn`).
- Avisar `Deficit` si no hay unidad libre para reemplazar.
- Pruebas de propiedades con `proptest` (lo piden las reglas comunes).
- Traza con `tracing` de un escenario completo (entregable «Trazar»).
- Confirmar con el profesor si `UnidadAsignada` puede entrar en la lista de lo que escucha E7.
- Guion «Leer antes de escribir» e informe de 2 páginas.

## Guion «Leer antes de escribir» (borrador)

- **Predecir:** con 5 réplicas, se cae el líder y luego otra réplica. ¿Se siguen confirmando comandos? *Sí: quedan 3 de 5, que es mayoría.* ¿Y si cae una tercera? *No: con 2 no hay mayoría; `proponer` devuelve `SinMayoria` y E7 no publica nada.*
- **Trazar:** con `timeouts_iguales`, ¿qué pasa en los primeros 200 ms? *A los 150 ms las 5 réplicas se postulan en el término 1, cada una vota por sí misma, nadie junta 3 votos (voto dividido). Luego cada una sortea un timeout distinto y en el término 2 o siguiente gana una.*
- **Romper:** ¿qué pasa si el líder confirma con `copias >= 2` en vez de mayoría? *En una partición 2–3 la minoría confirmaría entradas que la mayoría después borra: se pierden datos. La prueba de la partición 3–2 lo detecta.*
- **Modificar:** cambiar el reemplazo para que prefiera el mismo `tipo_ambulancia` que la averiada antes que la más cercana. *Tocar `EstadoDeDespacho::reemplazo` en `src/despacho.rs`.*
