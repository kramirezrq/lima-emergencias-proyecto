# E5 · Despachador

Implementa el puerto `Asignador` y el agente de eventos del documento
`docs/agentes/E5-despachador.md`. Usa los contratos existentes, sin modificarlos.

## Qué resuelve

- Edmonds–Karp propio: búsqueda BFS de caminos aumentantes y capacidades residuales.
- Red por tipos de unidad, demandas de doctrina e incidente, con una unidad por asignación.
- Tope por incidente igual al menor entre la doctrina y 12, contando planes ya aprobados.
- Reserva de la doctrina por tipo; para ambulancias nunca baja de una unidad apta libre.
- Compatibilidad de tipo de ambulancia: una III puede atender demanda de II, no al revés.
- Prioridad de E6 (descendente), orden de E6 y desempate por identificador; sin E6 usa
  la prioridad base normalizada de la doctrina. Busca flujo máximo, no costo mínimo ni una
  optimización global ponderada de prioridad.
- Déficit explícito por incidente y tipo en `Plan.deficit`.
- Propuestas con números positivos consecutivos, sin reutilizarlos.
- Sólo una propuesta vigente por agente. Una propuesta sustituida invalida la anterior.
- Únicamente una aprobación explícita del candidato actual publica `UnidadAsignada`.
  Una aprobación repetida u obsoleta no tiene efecto. Siempre se exige aprobación humana;
  cambiar `requiere_aprobacion` a false no habilita despacho automático en esta entrega.
- Las unidades de planes aprobados no aparecen como libres para otro plan.
- Invalidar un plan libera sus unidades, no las de otros planes, y propone reemplazo.
  Un rechazo vuelve a proponer con un número nuevo, sin despachar por sí solo.
- Un incidente corregido invalida los planes afectados antes de recalcular.
- Señal perdida, falta de acuse o avería invalidan los planes afectados. Los reemplazos
  también necesitan aprobación. GPS nuevo no equivale a acuse, y ninguna señal revive
  una unidad averiada.
- Un reporte de avería con baja confianza, NaN o marcado `DUDOSO:` no bloquea la unidad.

## Entrada y flota

`Despachador::nuevo(Vec<Unidad>)` exige flota explícita y rechaza identificadores vacíos
  o duplicados con `ErrorDespacho`. `Default` crea una flota vacía, nunca unidades
  inventadas. El simulador suministra mapa y doctrina mediante `Contexto`.

`PlanificadorDespacho::nuevo(&Doctrina)` valida la doctrina y ofrece el puerto
`Asignador`. `intentar_asignar` expone errores tipados, incluido agotamiento de IDs.
El puerto infalible devuelve un plan vacío con ID centinela 0 sólo si los IDs se
agotan; ese centinela nunca se publica por el agente. El agente deja de proponer
si no puede obtener un número positivo nuevo.

## Cómo ejecutar y comprobar

Desde la raíz del workspace, con Rust:

```bash
cargo test -p agente-despachador --locked
cargo test --workspace --locked --no-fail-fast
cargo fmt -p agente-despachador -- --check
cargo clippy --no-deps -p agente-despachador --all-targets -- -D warnings
cargo run --locked -p agente-despachador --example despacho_e5
```

La demo ejecuta el escenario real `plan_rechazado_repropone.json` del profesor con
el Despachador real y los eventos de aprobación/rechazo contenidos en ese archivo.
Imprime mensajes JSON y verifica los esperados; no llama servicios ni requiere claves.
Acepta como primer argumento otra ruta de escenario, pero no registra automáticamente
los otros agentes que un escenario pueda necesitar.

Las pruebas incluyen 1.000 redes con semilla frente a `petgraph::algo::ford_fulkerson`,
1.000 flotas/demandas contra un máximo independiente por tipo, suscripciones,
reserva, tipos de ambulancia, límites, planes simultáneos, duplicados, señales y
el escenario del profesor. Petgraph sólo aparece en dependencias de desarrollo.

## Responsabilidades y límites

- No calcula rutas ni elige una cama/destino. Eso corresponde a las unidades y E9.
  Escuchar cierres y camas no significa inventar caminos o reservas hospitalarias.
- La validación geográfica supone escenarios de la provincia de Lima. Los contratos
  no transportan provincia: no valida geografía externa ni demuestra por sí sola
  un cruce fuera de esos escenarios. El cruce de Serenazgo sólo se admite con la
  política de doctrina y gravedad urgente; no inventa un acuerdo de E7.
- No hay evento contractual de fin de servicio/liberación. Una llegada con distancia
  restante cero no libera a una unidad para otra emergencia: sigue ocupada hasta
  invalidación explícita. No puede deducir de un GPS que terminó su trabajo.
- El evento de acuse no lleva un identificador único de intento: la recuperación se
  vincula al incidente disponible en el contrato, sin afirmar protección frente a
  acuses antiguos del mismo incidente.
- No completa por sí solo los otros agentes, una interfaz gráfica, los hitos de E4
  o todos los escenarios del proyecto. La prueba de oráculo mide cardinalidad de flujo;
  no demuestra que una ruta sea transitable ni que exista una cama.

## Diseño y costo

`flujo` sólo conoce matrices y BFS. `red` traduce unidades/demandas y extrae el plan.
`politica` decide compatibilidad. `estado` calcula demanda restante y disponibilidad.
`planes` controla aprobación e invalidación; `agente` traduce los eventos del contrato.

Edmonds–Karp tiene cota O(V·E²) con listas de adyacencia. Aquí se usan matrices
residuales: O(V²) de memoria, O(V²) por BFS y cota conservadora O(V³·E) en tiempo.
Está pensada para las flotas y escenarios
del curso, no para una central real de tamaño ilimitado. No usa tokio, modelos o red.
