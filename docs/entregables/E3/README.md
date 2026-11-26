# E3 · Policía e Infraestructura: entregables

Rama de trabajo: `feat/e3-policia-infraestructura` (parte de `origin/profesor/canales-tokio`, que contiene `main` más el ejecutor `tokio` del Hito 4).

## Los seis entregables

| # | Entregable | Dónde está |
|---|---|---|
| 1 | Código | `agentes/policia/` y `agentes/infraestructura/` |
| 2 | Pruebas | `agentes/*/tests/` (unitarias, `proptest`, `tokio`) y dos escenarios dorados en `agentes/policia/escenarios/` |
| 3 | Traza | `TRAZA-patrulla_rodea_cierre_y_reapertura.txt` y `TRAZA-cierre_aisla_destino_y_patrulla_espera.txt`; se regeneran con el ejemplo `traza` |
| 4 | Guion «Leer antes de escribir» | `LEER-ANTES.md` |
| 5 | Informe técnico | `INFORME.md` |
| 6 | Demo de 5 minutos | `DEMO.md` y el ejemplo `demo` |

Diferencias con el documento del curso, supuestos y pedidos al profesor, con consultas priorizadas: `SOLICITUDES-AL-PROFESOR.md`.

Especificación de integración con E7, E5, E8, E1 y E2, y los siete puntos de la demostración: `INTEGRACION.md`. Los escenarios de integración están en `agentes/policia/escenarios/integracion/`.

## Cómo ejecutar

```powershell
# Pruebas de E3 (67) y de todo el workspace
cargo test -p agente-infraestructura -p agente-policia
cargo test --workspace

# Calidad, solo en los crates de E3
cargo fmt -p agente-policia -p agente-infraestructura --check
cargo clippy -p agente-policia -p agente-infraestructura --all-targets

# Demo sobre el simulador del núcleo
cargo run -p agente-policia --example demo
cargo run -p agente-policia --example demo -- romper

# Traza con tracing (agrega cada UnidadEn con nivel debug)
cargo run -p agente-policia --example traza
$env:RUST_LOG = "agente_policia=debug,agente_infraestructura=debug"; cargo run -p agente-policia --example traza

# Mediciones del informe (mapa real de Surco)
cargo run --release -p agente-policia --example medir
```

## Matriz de cumplimiento

Estado: ✔ completado · ◐ parcial · ✖ bloqueado. La columna de prueba es `crate / archivo de tests :: prueba`.

| Requisito | Estado | Evidencia | Prueba que lo valida |
|---|---|---|---|
| A* propio con heurística admisible y consistente | ✔ | `policia/src/astar.rs`, `calles.rs` | `policia/oraculo :: mismo_costo_que_el_oraculo_en_100_pares_del_mapa_real` |
| Ninguna ruta policial usa una calle cerrada (1 000 casos) | ✔ | `policia/src/transito.rs` | `policia/propiedades :: ninguna_ruta_usa_una_arista_cerrada` y `con_los_dos_agentes_...` |
| Destino inalcanzable sin colgarse | ✔ | `policia/src/patrulla.rs` | `policia/criterios :: destino_inalcanzable_no_cuelga_al_agente_...` |
| Detectar el destino inalcanzable también con la patrulla en camino | ✔ | `Patrulla::planificar`; consulta `Policia::sin_acceso()` | `policia/orden_de_eventos :: si_el_destino_queda_aislado_con_la_patrulla_en_camino_...` |
| Avisar el destino inalcanzable a otros agentes | ✖ | Falta un evento (solicitud A3); alternativas con los contratos actuales en A3 | — |
| Excepción de ambulancias | ✔ | `infraestructura/src/circulacion.rs` | `infraestructura/criterios :: cerrar_la_unica_calle_...`; `policia/escenarios :: la_ambulancia_llega_al_destino_aislado_y_la_patrulla_no` |
| Excepción de bomberos | ✔ | `infraestructura/src/circulacion.rs` | `infraestructura/criterios :: cerrar_la_unica_calle_...`; `infraestructura/propiedades :: los_cierres_valen_para_todos_menos_...` |
| Reapertura con peso original | ✔ | `infraestructura/src/red_vial.rs` | `infraestructura/criterios :: al_reabrir_la_arista_recupera_su_peso_original_...` |
| Cierre temporal con reapertura automática | ✔ | `Infraestructura::al_tick` | `infraestructura/criterios :: un_cierre_con_duracion_se_reabre_solo_y_una_sola_vez` |
| `StableGraph` con índices estables | ✔ | `infraestructura/src/red_vial.rs` | `infraestructura/propiedades :: el_grafo_es_estable_y_el_peso_base_nunca_se_pierde` |
| Pesos por tráfico e inundación sin perder el base | ✔ | `infraestructura/src/calle.rs` | `infraestructura/criterios :: trafico_e_inundacion_se_combinan_...` |
| Policía recalcula con pesos nuevos | ✔ | `Policia::ajustar_peso` | `policia/criterios :: un_recargo_de_peso_recalcula_la_ruta_...` |
| Publicar los cambios de peso entre agentes | ✖ | Falta un evento (solicitudes A1 y A2) | — |
| Eventos: `CalleCerrada`, `CalleReabierta`, `UnidadEn` | ✔ | `impl Agente` de ambos crates | `policia/escenarios :: los_escenarios_se_cumplen_con_los_agentes_reales_de_e3` |
| `UnidadAveriada` | ◐ | Solo por falla inyectada (supuesto C8) | `policia/criterios :: la_averia_programada_se_publica_una_vez_...` |
| `CalleCerrada` sin orden previa es un error | ✔ | `infraestructura/src/auditoria.rs`; también rechaza un cierre duplicado y un cierre tras una reapertura sin orden nueva | `infraestructura/criterios :: una_calle_cerrada_sin_orden_previa_es_un_error`; `infraestructura/auditoria_y_avisos` (4 pruebas) |
| Eventos duplicados o fuera de orden | ✔ | Asignación en espera de su incidente; eventos de calle atrasados se descartan por `t` (`policia/src/novedades.rs`); log idempotente | `policia/orden_de_eventos` (6 pruebas); `infraestructura/replicas :: aplicar_un_log_es_idempotente` (1 000 casos) |
| Latencia y confiabilidad del aviso | ◐ | Valores por emisor publicados en `CalleCerrada`; solo MML viene del documento (supuesto C1) | `infraestructura/auditoria_y_avisos :: cada_emisor_publica_su_latencia_...` |
| Robustez: aristas y nodos inexistentes, duplicados, duraciones inválidas, eventos repetidos | ✔ | Errores tipados en ambos crates | `infraestructura/criterios` (5 pruebas); `policia/criterios :: lo_que_no_le_corresponde_...` y `los_eventos_repetidos_...` |
| Actualizaciones concurrentes | ✔ | Estado con un solo dueño por agente | `infraestructura/concurrencia :: ordenes_concurrentes_...` |
| Hito 4: agentes sobre `tokio` con `mpsc` | ✔ | Ejecutor del núcleo, sin cambios en los agentes | `policia/canales_tokio :: mismos_eventos_que_el_simulador` y `corrida_larga_sin_bloqueos_ni_mensajes_perdidos` |
| Hito 5: cambios a todas las réplicas | ◐ | E3 listo: `RedVial::desde_registro`, `Infraestructura::recuperar` y Policía reproducible desde el log. Falta E7 (vacío, no escucha los eventos de calles) y decidir quién reinicia los agentes (B11 a B13) | `infraestructura/recuperacion` (3, una de 1 000 casos); `infraestructura/replicas` (3); `policia/recuperacion` (1) |
| Escenarios de integración con otros equipos | ◐ | 3 escenarios en `escenarios/integracion/`; la parte de E3 se cumple, el resto espera a E1, E2, E5, E7 y E8 | `policia/integracion` (3 pruebas) |
| Flagrancia: la PNP conduce y el serenazgo apoya | ◐ | La parte del serenazgo es de E4 y E5 | `policia/criterios :: en_un_robo_la_pnp_conduce_sin_esperar_al_serenazgo` |
| Dos escenarios dorados propios | ✔ | `agentes/policia/escenarios/*.json`, cargados como `lima_simulador::Escenario` y corridos en `Simulador` | `policia/escenarios` (8 pruebas, incluida `cada_json_de_la_carpeta_carga_en_el_simulador_y_se_corre`) |
| Escenarios de E3 del profesor | ◐ | Corren con dobles de E1, E5 y E8 | `policia/escenarios :: los_escenarios_se_cumplen_...` |
| Traza, guion, informe y demo | ✔ | Esta carpeta y `agentes/policia/examples/` | Ejecución de los ejemplos |
