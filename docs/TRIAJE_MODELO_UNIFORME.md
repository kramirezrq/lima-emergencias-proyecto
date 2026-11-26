# Por qué una cola distinta no reduce la media simple del modelo uniforme

Objeto: `simulador/src/comparacion.rs` de `5ebdddac`. Es un modelo de espera hasta tomar un recurso, no de llegada física ni de efecto clínico. El código y el criterio del curso permanecen intactos.

## Hipótesis explícitas

- Mismas llegadas, recursos inicialmente libres y número total de incidentes para las dos políticas.
- Cada servicio dura el mismo tiempo positivo `p`, independientemente de incidente, gravedad, posición, unidad y política.
- Recursos idénticos, sin cancelaciones, averías, cambios de capacidad, costos de traslado ni interrupciones de servicio en esta función.
- Política válida: devuelve un ID pendiente, no uno ajeno, y atiende todos los incidentes una sola vez. No omite lentos para bajar el denominador.
- El motor toma una unidad libre y atiende si hay cola; sólo espera si aún no llegó ningún pendiente. El puerto puede reordenar IDs pero no cambiar este mecanismo ni el reloj.

## Invariante general de este motor

Al inicio, las dos ejecuciones tienen el mismo vector de disponibilidad, el mismo contador de llegadas y la misma cantidad de trabajos pendientes. Supóngase iguales después de `k` atenciones. La siguiente unidad libre y el siguiente instante se determinan sólo por esas disponibilidades y, si la cola está vacía, por la siguiente llegada. Ambos motores incorporan exactamente las mismas nuevas llegadas, por lo que sus cantidades pendientes siguen iguales.

La política elige **qué ID** atender, pero ambas quitan **uno**, actualizan la misma unidad a `inicio + p` y no cambian el futuro de las llegadas. Por inducción, los instantes de comienzo (incluidas multiplicidades) son iguales para todas las políticas válidas del puerto. No se supone que los incidentes o sus esperas individuales sean iguales.

Para cada política completa y sin duplicados, la suma de esperas es:

`Σ W_i = Σ S_i − Σ A_i`

Aquí `S_i` son los instantes de comienzo de los servicios y `A_i` las llegadas de los mismos incidentes. Los dos sumandos son invariantes respecto del reordenamiento. Al dividir por el mismo `N`, la **media simple de espera es idéntica**. Si se midiera finalización en vez de comienzo, sumar el mismo `p` a cada incidente tampoco cambiaría la igualdad.

Por tanto, ninguna mejora que se limite a elegir otra cola en ese puerto puede dar una media simple estrictamente menor que FIFO con estas hipótesis. La conclusión incluye el priorizador aproximado configurado con costos uniformes; no se limita al de H1. Una muestra incompleta no está cubierta por la prueba y no es admisible para el requisito.

La espera ponderada por gravedad **no** tiene este invariante: `Σ g_i W_i` cambia al asociar cada instante con otra gravedad. Puede mejorar sin cambiar la media simple. Eso favorece a los graves en el modelo, pero no satisface otro criterio por sustitución de métrica.

## Fórmula cerrada para las diez entradas originales

Son `N=12`, `m=2`, `p=60 s`; las llegadas generadas están en `[0,40]`. Sean `a0 ≤ a1` las dos primeras llegadas, contando empates. Todos los incidentes habrán llegado antes de que termine el primer servicio. Los comienzos son:

- `a0 + 60 k`, para `k=0,…,5`;
- `a1 + 60 k`, para `k=0,…,5`.

Así:

`Σ S = 6(a0+a1) + 1800`

`W_media = 150 + (a0+a1)/2 − Σ A/12`.

El oráculo Python usa esta fórmula y las entradas crudas guardadas, sin llamar al motor ni al resumen Rust. El arnés también enumera todos los órdenes de casos pequeños con diferentes llegadas y capacidades, como contraste empírico adicional; esa enumeración no reemplaza la demostración ni se cuenta como nuevas semillas del requisito.

## Qué no demuestra

No demuestra que FIFO sea mejor para utilidad, gravedad ponderada, atención clínica real, servicios heterogéneos, flotas con tipos/rutas, fallas o restricciones distintas. El ensayo heterogéneo ya declarado usa costos por incidente y un recurso; rompe deliberadamente la hipótesis de tiempo uniforme. Su 9/10, con derrota de semilla 4, no se puede trasladar al ensayo uniforme.

## Decisión técnica a contrastar con las mediciones

Si los resultados reproducen el invariante, **H3 queda F declarada** bajo la condición uniforme de 8/10. No se ajustan semillas, umbral, denominador, tiempos, pesos ni código provisto para alcanzar un verde. Tampoco se propone un parche de ordenación que matemáticamente no puede lograr esa mejora en este modelo. La cota de utilidad de la cartera es un resultado distinto y conserva su alcance previo.

Una eventual redefinición del criterio corresponde a quien lo autorice. Este diagnóstico no la solicita como requisito para reportar el rojo ni la aplica por su cuenta.
