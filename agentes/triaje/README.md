# Triaje — H1, aproximación H3 y revisión de planes H5

> **Estado actual de H3: C con reserva en el banco heterogéneo**, nueve victorias de promedio simple en diez semillas; la semilla4 pierde. No es una mejora ponderada ni un verde del control uniforme. Ver [estado final y reserva textual](../../docs/ESTADO_FINAL.md) y [demostración íntegra del modelo uniforme](../../docs/TRIAJE_MODELO_UNIFORME.md). Las mediciones y el límite matemático que siguen se conservan, sin nuevas semillas o cambios de código.

Este agente **prioriza**, no asigna unidades ni cambia contratos. La prioridad
clínica de doctrina se conserva: triajeI–IV→5/4/3/2. Sin estimaciones explícitas,
`Triaje::default()` conserva el comportamiento H1 y sus salidas doradas.

## Aproximación: problema preciso

La cartera es mochila0/1: con costos enteros positivos `c_i`, utilidades enteras
positivas `v_i` y presupuesto explícitoB, maximiza la suma de valores bajo
`sum(c_i)≤B`, usando cada incidente a lo más una vez. El costo expresa esfuerzo
estimado de un recurso homogéneo; **no se infiere de gravedad, GPS o camas ni se
inventa una capacidad global de flota a partir de la doctrina**. El llamador debe
aportar estimaciones justificadas. Son decisiones operacionales del modelo del
curso, no recomendaciones clínicas para personas reales.

`mochila::aproximar` ordena densidades por productos cruzadosu128, agrega lo que
cabe y compara con el mejor elemento individual que quepa. Desempata por ID,
no usa azar y no modifica entradas. Aritmética de costos por presupuesto
restante, valoresu128 y máximo4096 casos; rechaza costos/valores cero, IDs vacíos
y repetidos. Presupuesto cero es válido y produce cartera vacía. Un caso que
por sí solo excedeB no es una entrada corrupta, sólo no cabe en esa cartera.

### Cota y derivación

Se descartan elementos con `c_i>B` (tampoco pertenecen a una solución factible).
Si todos los restantes caben juntos, la solución es óptima. En otro caso, seaP
el prefijo por densidad anterior al primer elementoj que ya no cabe. El óptimo
fraccionario —cota superior del óptimo0/1— vale como máximo `valor(P)+v_j`.
El greedy con saltos contieneP y su valorG no es menor que `valor(P)`. El mejor
individualS tiene valor al menos `v_j`. Por tanto `OPT≤G+S≤2·max(G,S)`, y la
cartera devuelta satisface **`valor≥OPT/2`**. No se anuncia que sea óptima.
El oráculo exhaustivo existe sólo en pruebas con≤10 elementos, no en producción.

**La cota es de utilidad de la cartera**, no de tiempo de respuesta ni de la cola
clínica completa. No se traslada esa garantía a una suma de objetivos diferentes.
La complejidad del algoritmo de cartera esO(nlogn) y su espacioO(n).

## Conexión con el puerto y el agente

- `ConfiguracionTriaje::nueva(B, Vec<Estimacion>)` valida la configuración.
- `PriorizadorAproximado::nuevo(&doctrina,&config).evaluar(&cola)` devuelve el
  orden y la cartera, o un error tipado. También implementa el puerto existente.
- `Triaje::configurado(config)` usa esa evaluación desde **manejar** al recibir
  incidentes y conserva el resultado en `cartera()`. No es sólo un helper de test.
- Se publica **toda** la cola: la cartera recomienda prioridades dentro de la
  misma categoría clínica; no oculta el resto ni autoriza ejecutar un despacho.
  El orden conserva primero la prioridad clínica, luego los rechazos, la
  pertenencia a la cartera y el costo estimado. Los empates restantes son FIFO
  y, a igual llegada, por ID, como en H1.
- `prioridad_base` y la puntuación clínica no se cambian para maquillar una
  selección. Un crítico no cae detrás de un leve porque sea más caro o se
  rechace su plan. La cota de cartera no es una garantía de optimalidad de ese
  orden compuesto conservador.
- Si falta una estimación, `ultimo_error()` lo indica, `cartera()` queda vacía
  (None) y se publican prioridades H1 de todos los casos; no se inventa un costo
  ni se declara una cartera optimizada. El puerto sin canal de errores conserva
  la misma alternativa base; usar `evaluar` si se necesita el error explícito.

## Repriorización H5

Además de las entradas H1, observa `PlanPropuesto`, `PlanRechazado`,
`PlanAprobado` y `PlanInvalidado`, ya presentes en contratos. El plan vigente
identifica los incidentes propuestos por E5. Al rechazarse, se incrementa una
cuenta operacional por incidente y se vuelve a publicar la cola: a igual
prioridad clínica, pasan primero los casos con menos rechazos. Nunca cambia
el nivel de triaje ni emite `UnidadAsignada`.

Los IDs de plan positivos y crecientes son los del contrato de E5. Un rechazo
sin plan, viejo, repetido, aprobado o invalidado no modifica prioridades. Un
plan anterior no sustituye al vigente y una repetición no aumenta dos veces la
cuenta. No se interpreta el texto libre del motivo como instrucción o costo.

Esta política propone una alternativa al plan rechazado; no resuelve por sí
sola falta de flota, cambios de ruta, un motivo humano ambiguo o factibilidad
clínica. No garantiza ausencia de espera indefinida. El seguimiento es local,
no persistente: reinicios con reutilización de IDs requieren coordinación del
controlador; no se inventó un epoch nuevo en contratos.

## FIFO: dos modelos que no se deben confundir

1. `comparar_fifo_base` conserva el diagnóstico anterior con `lima_simulador::atender`:
   servicios uniformes,12 llegadas, dos recursos,60s de servicio. Reordenar una
   cola work-conserving de trabajos iguales no reduce su media simple; una
   mejora ponderada **no** acredita8/10 en media simple. La prueba original
   `servicio_uniforme_puede_mejorar_ponderada_sin_mejorar_media_simple` permanece.
2. `comparar_fifo` usa el agente real en el Simulador para calcular el orden de
   un lote de40 llegadas simultáneas. Después mide un recurso serial con costos
   heterogéneos declarados de10–500s estimados, prioridad base1–5, utilidad
   `base·100`, presupuesto `sum(costos)/2`. Las dos políticas reciben exactamente
   los mismos incidentes/costos y **atienden todos**. Son tiempos estimados de
   ese lote, no rutas/arribos físicos de ambulancias.

Se publican por separado media simple de espera, media simple de finalización
(respuesta estimada) y media ponderada. No se descartan los lentos para bajar la
media. `comparacion::medir` rechaza un orden incompleto, duplicado o desconocido.
Los escenarios son semillas1..10, predeclaradas junto con distribución y LCG
antes de medir. No se buscan otras semillas después de ver el resultado.

Resultado observado: **9/10 mejoras de media simple**, con los40 casos
atendidos por política. La semilla4 **empeora**:5700,1s frente a5648,3s de FIFO,
aunque mejore su ponderada. Ese rojo comparativo se conserva y no se cuenta
como victoria. El benchmark no demuestra superioridad en cualquier escenario
ni modifica el control uniforme. Si el criterio del profesor exigiese8/10 sólo
en el servidor uniforme, esa exigencia no se cumple y no puede arreglarse
cambiando el orden: habría que acordar el modelo, no cambiar la métrica a escondidas.

## Pruebas y ejecución

Desde la raíz del repositorio, con Rust y las dependencias disponibles:

```sh
cargo test --locked -p agente-triaje --no-fail-fast -- --nocapture
cargo clippy --locked --no-deps -p agente-triaje --all-targets -- -D warnings
cargo run --locked -p agente-triaje --example comparar_fifo
cargo run --locked -p agente-triaje --example comparar_fifo_base
```

El placeholder ignorado fue sustituido por criterios activos. Pruebas cubren:
1000 instancias contra fuerza bruta≤10, ejemplo que obliga a elegir el mejor
individual, enterosu64 extremos, límites/duplicados, configuración del agente,
mapa clínico, conservación de la cola, las10 semillas y rechazo vigente versus
viejo/duplicado/aprobado/invalidado. Las pruebas H1 se conservan.

Un arnés externo (no dependencia productiva entre agentes) compone E5+E6:
el plan A rechazado deja paso al incidente B, el duplicado no lo revierte y
sólo tras aprobación explícita aparece `UnidadAsignada`. Controles negativos
en copias y **targets diferentes** retiran el mejor individual o desactivan el
rechazo; los casos correspondientes deben fallar. Ningún caso necesita llamar
un modelo, abrir red pública, disponer de camas reales o usar datos personales.

H4 de E6 (comparación específica por canalesTokio), persistencia de su estado,
wiring con Águila y el proyecto completo no se acreditan por esta entrega.
