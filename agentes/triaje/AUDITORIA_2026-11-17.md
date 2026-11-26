# Auditoría y plan de cumplimiento de E6

Fecha: 17 de noviembre de 2026. Repositorio: `kramirezrq/lima-emergencias`.

E6 tiene una línea base H1 funcional, ahora reforzada con validación, pruebas de propiedades,
dorados y evidencia reproducible. **No está completo el proyecto E6:** faltan el modelo y la
aproximación H3, la métrica de respuesta acordada, el ejecutor H4 y el ciclo de rechazo H5.
Este informe distingue implementación, medición y decisiones aún no acordadas.

## Alcance y procedencia

| Referencia auditada | Estado observado |
| --- | --- |
| `main`, `25bdc34e79717391c2665de422b8d238655a19a9` | Núcleo del profesor en esta copia |
| `equipo/E6-triaje`, `66c5d62c582931262716c56f58cca4938b610fe0` | 6 commits por delante de main |
| `equipo/E6-triaje-valentino`, `4e81fd24986ff62b5a785e219ee07475e3353b33` | 2 commits por delante de E6; incluye el puerto oficial |
| [PR 1](https://github.com/kramirezrq/lima-emergencias/pull/1) | Borrador; CI del commit anterior aprobado |

Se revisaron `README.md`, `docs/agentes/E6-triaje.md`, hitos H1–H5, contratos,
doctrina JSON, simulador, falsos, código y pruebas E6, y las plantillas E5/E9 presentes
en la rama auditada. También se contrastaron los tres documentos del profesor adjuntos.
El esquema ejecutable de `contratos` prevalece para serializar; los ejemplos documentales
anteriores no justifican crear eventos o cambiar firmas unilateralmente.

No se pudo consultar `codeplai/lima-emergencias`: no se certifica que esta copia esté
sincronizada con el profesor ni con todas las ramas de los otros equipos. Los avances de
E5/E9 fuera de esta rama no están evaluados. No hay `AGENTS.md` en el árbol auditado.

## Hallazgos y correcciones

| Prioridad | Hallazgo y efecto | Acción y evidencia |
| --- | --- | --- |
| Alta | Tiempo negativo se guardaba como llegada válida y podía adelantar un incidente | Validación finita y no negativa antes de insertar; regresión prueba que un reporte corregido conserva la posibilidad de usar el ID |
| Alta | `nivel_emergencia` 0, 4 o 255 se aceptaba con doctrina cuyo máximo es 3 | Validación según el máximo de la doctrina; prueba con un máximo modificado a 2 |
| Media | Puerto directo podía emitir 1.2 ante prioridad base 6 en una doctrina construida/modificada en memoria | Validación compartida de incidente y base; omite entradas inválidas y documenta la política |
| Media | No existían propiedades ni dorados propios de E6 | Tres propiedades de 128 casos cada una y dos JSON con salida E6 completa esperada |
| Media | Errores y duplicados no dejaban diagnóstico | Errores tipados locales y `tracing`; ejemplo sin reloj de pared y registro JSON reproducible |
| Media | CI cubría biblioteca pero no todos los tests/ejemplos con Clippy | Clippy E6 con `--all-targets --no-deps`; ejecución y comparación de evidencias |
| Alta pendiente | Ordenar por base no es una aproximación NP-difícil | Formalizar la optimización y su cota con Sebastian antes de afirmar H3 |
| Alta pendiente | Eventos de unidades/camas no cambian prioridades; cola nunca retira atendidos | Definir proyección y ciclo de vida con E5/E9; no inferir disponibilidad de un GPS |
| Alta pendiente | E6 no escucha rechazos/invalidation y falta asociación plan–incidente | Acordar con E5/E8 restricciones, versiones e idempotencia antes de reordenar |

Las cuatro pruebas de `validacion_entrada.rs` fallaron contra la base y pasan con la
corrección. No se cambian `contratos`, doctrina oficial ni agentes de otros equipos.
`Cargo.lock` incorpora las dependencias de validación, observabilidad y pruebas de E6.
La validación local no sustituye el validador de admisión ni cambia el alcance del simulador.

## Qué está demostrado

| Requisito | Estado y evidencia |
| --- | --- |
| Implementar `Agente` y `PriorizadorDeIncidentes` | Implementado; pruebas de puerto y simulador |
| Triaje I/II/III/IV a 5/4/3/2 | Probado; no se confunde con `nivel_emergencia` |
| Doctrina como fuente de prioridad | Siete tipos y cambio de regla válido probados; el JSON no se modifica |
| Desempate reproducible | Base descendente, llegada ascendente e ID; propiedades de permutación |
| Idempotencia de reportes | Duplicado no cambia prioridad ni antigüedad; no duplica eventos |
| Código aislado del transporte | E6 depende de contratos y librerías de apoyo, sin Tokio ni otros agentes |
| Dos escenarios dorados | Disponibles en `agentes/triaje/escenarios/`, ejecutados con el simulador oficial |
| Pruebas de propiedades | 3 propiedades × 128 casos; semilla 20261117 |
| Traza | `evidencias/traza_medico.jsonl` y `registro_medico.json`, obtenidos ejecutando el escenario |
| Guion de cuatro preguntas | `GUION_LEER_ANTES_DE_ESCRIBIR.md`; corresponde a H1 |
| Aproximación y óptimo para n <= 10 | Pendiente; el ordenamiento H1 no es un oráculo ni una aproximación con cota |
| Mejor tiempo medio frente a FIFO en 8/10 | No demostrado; experimento diagnóstico da 0/10 victorias en media simple |
| Tokio/mpsc y equivalencia | Pendiente H4; no existe `adaptadores/canales-tokio` en este árbol |
| Repriorización tras rechazo | Pendiente H5; no se simula éxito republicando la misma lista |
| Paper de 2 páginas y demo integrada de 5 minutos | Pendientes; datos actuales sirven como línea base, no como resultados H3 |

Los dorados de E6 usan el esquema `Escenario` del núcleo y agregan `salidas_e6` para
comprobar exactamente todos los mensajes del agente. No se altera el contador de 15
archivos de la carpeta global. Los dorados verifican H1, no despacho ni respuesta física.
El caso de clínica sin camas conserva la priorización del incidente; E6 no reserva ni deriva.

## Resultados y límites de la medición

Entorno de esta ejecución: Linux x86_64, Rust 1.100.0, dependencias fijadas en `Cargo.lock`.

| Comprobación | Resultado |
| --- | --- |
| Workspace antes de las correcciones | 82 aprobadas, 0 fallidas, 13 omitidas |
| E6 después de las correcciones | 23 aprobadas, 0 fallidas, 1 omitida |
| Workspace después de las correcciones | 93 aprobadas, 0 fallidas, 13 omitidas |
| Formato E6 | Correcto |
| Clippy E6 biblioteca, pruebas y ejemplos | Correcto con advertencias como error |
| Repetición de CSV, registro y traza | Comparación exacta de archivos |

Una prueba omitida no cuenta como aprobada. Las 13 omisiones pertenecen a criterios
pendientes de los equipos; la de E6 conserva explícitamente H3/H5 pendientes.

El CSV `evidencias/fifo_linea_base.csv` proviene de `examples/comparar_fifo.rs`:
semillas 1..10 fijadas antes de medir, 12 incidentes médicos por semilla, 2 unidades iguales,
servicio fijo de 60 s, llegadas enteras uniformes entre 0 y 40 s, gravedad entre 1 y 5.
Se usa el fallback médico oficial sin triaje para este experimento sintético, con `StdRng`
y versiones fijadas. No se eligieron semillas según los resultados.

- **Media simple: 0/10 victorias**; FIFO y E6 son iguales dentro de tolerancia 1e-9.
- **Espera ponderada por gravedad: 10/10 victorias** de E6.
- No se midieron aquí rutas, llegada física, demandas por tipo ni aprobación humana.
- No existe razón de aproximación medida: todavía no hay modelo ni óptimo implementados.

Con recursos idénticos, servicio uniforme y el mismo trabajo atendido, el orden no cambia
la suma de instantes de inicio; tampoco cambia la suma de llegadas. Por ello no mejora
la media simple, aunque sí puede cambiar la ponderada. La prueba `metricas_fifo.rs`
conserva un contraejemplo mínimo: ambas medias son 99 s, pero cambia la ponderada.

Además, `simulador/src/metricas.rs` llama tiempo de respuesta al intervalo hasta la primera
`UnidadAsignada`; el documento de doctrina habla de llegada de la primera unidad. Hay
una discrepancia que debe resolver el profesor: ni despacho ni espera ponderada deben
presentarse como llegada física. También se debe reportar cobertura/incidentes sin atender
para no mejorar artificialmente la media excluyendo los casos difíciles.

## Diagnóstico algorítmico y acuerdos de integración

La estrategia actual ordena n incidentes en O(n log n) y usa O(n) espacio auxiliar. Cada
nuevo reporte vuelve a publicar la cola completa: una ráfaga de n incidentes puede emitir
n(n+1)/2 mensajes y acumular O(n² log n) trabajo de ordenamiento. No hay envejecimiento,
consumo de recursos ni baja de atendidos. El ordenamiento por sí solo no es NP-difícil.

Para H3 debe definirse qué conjunto se puede atender, con qué recursos y qué beneficio se
maximiza. Una mochila escalar es una propuesta posible, no una equivalencia automática:
sumar ambulancias y bomberos en un solo presupuesto permite selecciones físicamente
inviables. La cota que Sebastian demuestre debe corresponder al modelo implementado y
contrastarse contra fuerza bruta independiente para n <= 10. No demuestra por sí sola
mejora del tiempo medio.

`PriorizadorDeIncidentes` recibe solamente `&[Incidente]`. El contexto puede residir en una
estrategia construida con datos conocidos sin modificar la firma. Antes hay que acordar:

| Con quién | Decisión concreta | Evidencia necesaria para cerrarla |
| --- | --- | --- |
| E5 y profesor | Disponibilidad por tipo, reserva, presupuesto y demanda desde doctrina | Ejemplos factibles e infactibles compartidos; no usar `UnidadEn` como disponibilidad |
| E5/E8 | Qué incidentes pertenecen al plan; qué cambia con rechazo/invalidation | Secuencia proponer–rechazar–recalcular finita; duplicados y plan desconocido no causan bucles |
| E5/E1 | Cuándo un incidente sale de la cola y cómo vuelve tras un fallo | Prueba de atención/asignación parcial y reasignación sin perder el incidente |
| E9 | Camas por especialidad, datos desconocidos frente a cero y vigencia | Casos de cero, dato ausente y actualización; sin negar prioridad por cupo |
| Profesor | Métrica y umbral de 8/10; si se mide despacho, llegada o ponderación | Definición escrita, escenarios idénticos y denominadores/cobertura explícitos |

## Próximas entregas por responsable

| Orden | Responsable | Entrega | Cierra cuando |
| --- | --- | --- | --- |
| 1 | Valentino | Revisar este cambio y el PR 1; llevarlos a E6 tras revisión del equipo | CI del commit a integrar aprobado y pruebas anteriores conservadas |
| 2 | Valentino con E5/E8/E9 y profesor | Resolver los acuerdos anteriores y registrar decisiones | Entradas/salidas y semántica confirmadas, sin editar contratos unilateralmente |
| 3 | Sebastian | Modelo, algoritmo aproximado, complejidad, cota y oráculo independiente | Casos n <= 10 cumplen factibilidad y cota, incluidos adversarios y capacidad cero |
| 4 | Simon | Banco de diez semillas, métrica acordada, cobertura y comparación del algoritmo final | Resultados reproducibles con FIFO y óptimo donde corresponda; sin reemplazar una métrica por otra |
| 5 | Valentino | Conectar estrategia, ciclo de vida y adaptador de referencia Tokio | Dorados equivalentes al simulador y rechazo sin bucles; trazas de integración |
| 6 | Simon con revisión de ambos | Paper de 2 páginas, guion actualizado y demo de 5 minutos | Cada afirmación tiene prueba o resultado medido; fallo elegido se demuestra en vivo |

El informe no afirma cumplimiento total ni asigna un porcentaje artificial a hitos distintos.
Las correcciones de calidad permiten avanzar sin invadir el núcleo algorítmico de Sebastian
ni cerrar de forma ficticia las mediciones e integración que dependen de acuerdos del curso.
