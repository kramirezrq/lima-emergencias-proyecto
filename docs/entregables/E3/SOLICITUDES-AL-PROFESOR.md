# E3 · Diferencias encontradas, supuestos y solicitudes al profesor

Nada de lo que sigue se resolvió cambiando `contratos`, el simulador ni el trabajo de otros equipos. Cada punto dice qué se implementó mientras tanto y qué se pide confirmar.

## Consultas priorizadas (2026-11-17)

**Bloqueante** = sin la respuesta no se puede cerrar un requisito o un hito. **Aclaración** = E3 ya tiene una solución que funciona y solo se pide confirmarla. El detalle técnico de E7, E5, E8, E1 y E2 está en `INTEGRACION.md`.

| Prioridad | Tipo | Ref. | Pregunta | Qué se cierra con la respuesta |
|---|---|---|---|---|
| 1 | Bloqueante | A1, A2 | ¿Se agregan `PesoActualizado` y `OrdenPeso` (o equivalentes) para publicar y ordenar cambios de peso? | Hito 2: pesos por tráfico e inundación entre agentes |
| 2 | Bloqueante | B11, B12 | ¿E7 replicará `OrdenCierre`, `CalleCerrada` y `CalleReabierta`? Sin `OrdenCierre` una réplica no sabe cuándo reabrir. | Hito 5: cambios a todas las réplicas |
| 3 | Bloqueante | B13 | Tras caer la central, ¿quién reinicia los agentes de E3 con el log: el núcleo o el ejecutor? E7 no puede importar crates de E3. | Hito 5: recuperación (E3 ya tiene `Infraestructura::recuperar`) |
| 4 | Bloqueante | A3 | ¿Se agrega `DestinoInalcanzable`? Si no, ¿se autoriza que la patrulla avise por `MensajeRadio` (opción 1)? | Criterio «la unidad reporta destino inalcanzable» |
| 5 | Bloqueante para el PR | B7 | ¿Cuándo se une `profesor/canales-tokio` a `main`? La rama de E3 parte de ella. | Pull Request de E3 sin arrastrar un commit ajeno |
| 6 | Aclaración | B6 | ¿Los escenarios propios pueden quedarse en `agentes/policia/escenarios/`, como los de E9, si `escenarios/` exige 15 archivos? | Entregable 2 |
| 7 | Aclaración | B8 | ¿El núcleo fijará el orden entre eventos y tick dentro de un mismo instante? E3 ya da lo mismo en ambos órdenes (D7). | Equivalencia simulador–tokio para todos los equipos |
| 8 | Aclaración | C1 | ¿Se confirman la latencia y la confiabilidad de ATU, PNP y DISTRITO? Solo MML viene del documento. | Campos de `CalleCerrada` |
| 9 | Aclaración | B14 | ¿Cómo se libera una patrulla en misión cuando E8 invalida su plan? Policía no escucha `PlanInvalidado`. | Criterio de E5 y E8 «un plan invalidado deja de ejecutarse» |
| 10 | Aclaración | B15 | ¿E5 y E8 deben escuchar `CalleReabierta`? Hoy no la escuchan: Águila mostraría la calle cerrada para siempre. | Mapa de Águila y plan de E5 |
| 11 | Aclaración | B9 | ¿Se acepta `petgraph` como dependencia de `agente-infraestructura`? | Regla de dependencias del README |
| 12 | Aclaración | B4, A4 | ¿Qué debe hacer Infraestructura con `IncidenteReportado`? ¿Hace falta `OrdenReapertura`? | Alcance de Infraestructura |

## A. Solicitudes de contrato (bloquean parte de un hito)

| # | Qué falta | Efecto hoy | Propuesta concreta |
|---|---|---|---|
| A1 | Un evento para publicar cambios de peso (tráfico, inundación). El Hito 2 pide «pesos por tráfico e inundación» y la ficha dice que Infraestructura «publica los cambios». | Infraestructura mantiene los pesos (`RedVial::ajustar_peso`) y Policía sabe usarlos (`Policia::ajustar_peso`), pero ningún evento los conecta: en una corrida integrada los pesos no cambian. Las pruebas llaman a los dos métodos directamente. | `PesoActualizado { arista: AristaId, causa: "trafico" o "inundacion", factor: f64 }`, con `factor ≥ 1` y `1` para quitar el recargo. Lo publica E3; lo escuchan E1 a E5. |
| A2 | Quién ordena un cambio de peso. `OrdenCierre` solo cierra. | No hay entrada del simulador que dispare un recargo. | `OrdenPeso { arista, causa, factor, duracion_s: Option<f64>, emisor }`, generada por el simulador como `OrdenCierre`. |
| A3 | Un evento para avisar «destino inalcanzable». El criterio dice que la unidad «reporta destino inalcanzable». | La patrulla lo registra con `tracing` (nivel `WARN`), conserva la misión, sigue publicando `UnidadEn` desde su sitio y retoma al reabrirse una calle. E5 no se entera y no puede reasignar. | `DestinoInalcanzable { unidad, incidente }`, publicado por E1 a E4 y escuchado por E5. No se usó `UnidadAveriada` porque la unidad no está averiada. Ver «Alternativas para A3» más abajo. |
| A4 | Reabrir antes de tiempo un cierre, o reabrir uno sin duración. | Un cierre sin `duracion_s` queda cerrado hasta el final de la simulación. | `OrdenReapertura { arista, emisor }`. |

### Alternativas para A3 con los contratos actuales

Mientras no exista el evento, E3 dejó el dato disponible sin publicar nada nuevo: `Policia::sin_acceso()` devuelve las patrullas en misión cuyo destino no tiene camino abierto, con su incidente. Lo usan las pruebas y lo podría consultar un banco de pruebas o Águila. Hay tres formas de avisar con los eventos que ya existen. **Ninguna se implementó**, porque todas usan un evento en un papel que el contrato no le asigna:

| Opción | Cómo sería | Por qué no se hizo sin confirmación |
|---|---|---|
| 1. `MensajeRadio` de la patrulla | Policía publica `MensajeRadio { unidad, texto: "calle bloqueada, destino inalcanzable" }`; E10 lo clasifica como `CalleBloqueada` y publica `ReporteDeCampo`, que E5 ya escucha. | El contrato dice que `MensajeRadio` lo genera el simulador (o la voz a texto). Además depende de E10 y de un LLM. |
| 2. Deducirlo de `UnidadEn` | E5 detecta una patrulla con misión que reporta el mismo nodo y el mismo `restante_m > 0` tick tras tick. | Es una inferencia frágil y traslada a E5 una regla que es de E3. |
| 3. `UnidadAveriada { causa: "destino inalcanzable" }` | E5 la trataría como averiada y reasignaría. | Es falso: la unidad no está averiada y E5 la sacaría de la flota. |

Recomendación de E3: crear `DestinoInalcanzable` (A3). Si el profesor prefiere no tocar los contratos, la opción 1 es la única que no distorsiona el significado de un evento, pero debe autorizarla él.

## B. Diferencias entre el documento del curso y el repositorio

| # | Diferencia | Qué se implementó |
|---|---|---|
| B1 | El `.docx` adjunto al encargo es una versión anterior (9 equipos, sin E10) a la que está en el repositorio (10 equipos). La sección de E3 es idéntica en ambas. | Se trabajó con la versión del repositorio. |
| B2 | Lo que escucha E3: la ficha dice «IncidenteReportado, UnidadAsignada»; el cuadro general dice «IncidenteReportado, OrdenCierre»; `docs/agentes/` y los crates de arranque separan: Policía escucha `IncidenteReportado`, `UnidadAsignada`, `CalleCerrada` y `CalleReabierta`; Infraestructura, `IncidenteReportado` y `OrdenCierre`. | Lo del repositorio (lo fijan las pruebas `escucha_lo_que_dice_su_documento`). |
| B3 | «Policía cierra y reabre calles» (cuadro de entregas e hito de la semana 7) frente a `E3-policia.md`: «Fuera de alcance: cierres de calle (es del agente Infraestructura)». | Cierra Infraestructura. La PNP cierra una calle enviando `OrdenCierre` con `emisor: PNP`. |
| B4 | Infraestructura escucha `IncidenteReportado`, pero ningún documento dice qué hace con él. | Lo recibe y lo anota en la traza; no cambia calles ni pesos. Si debe generar tráfico alrededor del incidente, hace falta A1. |
| B5 | `CalleCerrada.emisor` es `String` en el documento y el enum `Emisor` en `contratos`. `IncidenteReportado` tiene en `contratos` campos que el documento no lista (`distrito`, `triaje`, `heridos`, `demanda`). | Los tipos de `contratos`. |
| B6 | El entregable pide «dos escenarios dorados en `escenarios/*.json`», pero `simulador/tests/escenarios.rs` exige exactamente 15 archivos ahí y Águila los trae en un catálogo fijo. | Como E9: los dos escenarios propios están en `agentes/policia/escenarios/`. Además se corren los dos del profesor que son de E3 (`calle_cerrada_y_reapertura`, `destino_inalcanzable`). |
| B7 | El ejecutor `tokio` del Hito 4 solo existe en la rama `origin/profesor/canales-tokio`, no en `main`. | La rama de trabajo parte de esa rama (que contiene `main`). Hasta que el profesor la una, un Pull Request hacia `main` mostrará también ese commit. |
| B8 | En un mismo instante el simulador entrega los eventos en cadena **después** del tick y el ejecutor `tokio` **antes**. Con una `OrdenCierre` en un instante de tick, el `UnidadEn` de ese instante salía distinto en uno y otro. | Policía reporta los cambios de un instante desde el tick siguiente (`Patrulla::conservar_reporte`), así que da lo mismo en ambos. Conviene que el núcleo fije ese orden para todos los equipos. |
| B9 | README: «un agente solo depende de `contratos`» y «`petgraph` vive en `adaptadores`»; la ficha de E3 pide `StableGraph` en Infraestructura. | `petgraph` es dependencia de `agente-infraestructura` (como en la rama de respaldo). `agente-policia` no depende de `petgraph` ni de Infraestructura en su código; sí en `dev-dependencies`, solo para las pruebas de integración y los ejemplos. |
| B11 | Réplicas (Hito 5): el documento dice que E7 escucha «todos los eventos, para replicarlos», pero `agentes/consenso` solo escucha `IncidenteReportado`, `UnidadAveriada`, `PlanAprobado` y `SolicitudCruce`, y su `manejar` está vacío. No existe todavía un mecanismo de replicación ni un puerto de E7 al que E3 pueda entregar sus cambios. | E3 publica `CalleCerrada` y `CalleReabierta` en el bus como cualquier evento, y `RedVial::aplicar` reconstruye el estado de las calles a partir de esos eventos de forma determinista e idempotente. Se pide confirmar que E7 agregará `CalleCerrada` y `CalleReabierta` a lo que replica. |
| B10 | Existe `origin/equipo/E3-policia-infraestructura-respaldo` con un intento anterior del Hito 1 (borra la arista del `StableGraph` al cerrar y, si no hay camino, descarta la asignación). | No se tocó ni se reutilizó. La implementación nueva no borra aristas. |
| B12 | `CalleCerrada` no trae la duración del cierre. Una réplica que solo guarda `CalleCerrada` y `CalleReabierta` no sabe cuándo reabrir (prueba `sin_las_ordenes_en_el_log_la_replica_no_sabe_cuando_reabrir`). | E3 reconstruye los vencimientos con `OrdenCierre` + `CalleCerrada` (`RedVial::desde_registro`, `Infraestructura::recuperar`). Se pide que E7 replique también `OrdenCierre`; no hace falta cambiar ningún contrato. |
| B13 | Nadie tiene asignado reiniciar los agentes tras la caída de la central, y E7 no puede importar crates de otros equipos. | E3 expone `Infraestructura::recuperar(mapa, log)` y Policía retoma reproduciendo el log. Falta decidir quién lo llama (núcleo o ejecutor). |
| B14 | E5 dice que `PlanInvalidado` «libera las unidades», pero no hay un evento que lo diga a la unidad y Policía no escucha `PlanInvalidado`. | La patrulla sigue su misión hasta que la reasignan con otra `UnidadAsignada`. |
| B15 | E5 y E8 escuchan `CalleCerrada` pero no `CalleReabierta`. | E3 publica las dos; el efecto sería un mapa y un plan con calles cerradas para siempre. Se informa para que lo decidan E5, E8 y el profesor. |

## C. Supuestos del equipo (esperan confirmación)

| # | Supuesto | Dónde |
|---|---|---|
| C1 | Latencia y confiabilidad por emisor: MML 45 s y 0,9 (del ejemplo del documento); ATU 60 s y 0,85; PNP 20 s y 0,95; DISTRITO 30 s y 0,8 (propuestos). | `infraestructura/src/aviso.rs` |
| C2 | `CalleCerrada` se publica en el mismo instante de la orden (así lo exige `calle_cerrada_y_reapertura`: antes de 31 s para una orden a los 30 s). `latencia_s` es un dato informativo, no un retraso. | `infraestructura/src/lib.rs` |
| C3 | La reapertura ocurre en el primer tick en que `t ≥ orden + duracion_s`: como mucho un tick tarde si la duración no es múltiplo del tick. | `Infraestructura::al_tick` |
| C4 | Una orden sobre una calle ya cerrada no repite `CalleCerrada`; se conserva el vencimiento más largo, y un cierre indefinido gana siempre. Una calle que el mapa ya trae con `abierta: false` cuenta como cerrada sin plazo: una orden sobre ella no publica nada y nunca se reabre sola (en los mapas actuales no hay ninguna). | `RedVial::cerrar` |
| C5 | `duracion_s` nula es cierre indefinido; cero, negativa, infinita o NaN se rechaza (`ErrorDeCalles::DuracionInvalida`) y no cierra. | `vencimiento` en `lib.rs` |
| C6 | Si se cierra la calle que la patrulla está recorriendo, vuelve al nodo del que salió y replanifica desde ahí (pierde el avance en esa calle). Si la calle que recorre sigue abierta, la termina y se desvía en el siguiente nodo. | `Patrulla::ancla` |
| C7 | Sin acceso, `restante_m` es la distancia por la ruta habitual como si no hubiera cierres. | `Patrulla::planificar` |
| C8 | `UnidadAveriada`: ningún evento le indica a Policía que una patrulla se averió, así que la avería se inyecta desde el banco de pruebas (`Policia::con_averia`), igual que `UnidadFalsa::calla_entre`. | `policia/src/lib.rs` |
| C9 | «En robo con flagrancia, el serenazgo la apoya y la PNP conduce»: Policía atiende el robo en cuanto se le asigna, sin esperar ningún evento del serenazgo. La parte del serenazgo es de E4 y E5. | `tests/criterios.rs` |
| C10 | «Una `CalleCerrada` sin `OrdenCierre` previo es un error» se implementó como auditoría del registro (`auditar`), sin agregar suscripciones a Infraestructura. Es estricta: también rechaza un cierre duplicado y un cierre tras una reapertura sin orden nueva. Espera el registro en orden causal (el del simulador o el ejecutor), no el canónico. | `infraestructura/src/auditoria.rs` |
| C11 | Si `UnidadAsignada` llega antes que su `IncidenteReportado`, la asignación queda en espera y se cumple al llegar el incidente; una asignación posterior de la misma patrulla a otro incidente la cancela. | `policia/src/lib.rs` |
| C12 | Un `CalleCerrada` o `CalleReabierta` con `t` anterior al último aplicado a esa calle se descarta (gana el más reciente; con igual `t`, el que llega después). El simulador y el ejecutor ya entregan en orden: es una defensa para entregas desde réplicas. | `policia/src/novedades.rs` |

## D. Dependencias de otros equipos

| Equipo | Qué se necesita | Estado |
|---|---|---|
| E5 Despachador y E8 Comandante | `UnidadAsignada` real tras `PlanAprobado` | Crates de arranque vacíos. Las pruebas usan `UnidadAsignada` como entrada o el doble `DespachadorDePrueba`. |
| E1 Ambulancia y E2 Bomberos | Que usen la excepción de cierres | Crates de arranque vacíos. La regla está en `exceptuada` y `RedVial::transitable_para` y la prueba usa el doble `AmbulanciaDePrueba`. |
| E7 Consenso | Replicar el log a las réplicas (Hito 5) | Crate de arranque vacío y, según su `escucha` actual, no replicaría los eventos de calles (ver B11). E3 deja `RedVial::aplicar`: cualquier réplica que reciba el log queda igual que la central (probado con 5 réplicas y eventos repetidos). |
| Núcleo y E8 | Mostrar los escenarios de E3 en Águila | Águila solo corre escenarios con falsos; integrar agentes reales es del núcleo y de E8. |
