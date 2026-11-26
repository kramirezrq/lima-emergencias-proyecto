# E10 «Enlace de campo» — reparto entre los dos integrantes

El trabajo se parte por tema, no por archivo suelto: cada integrante tiene una mitad que se entiende sola, con su código, sus pruebas y su parte de la demostración.

## Resumen

| | **Henry Tovar**: Comunicación con las unidades | **Julia Rojas**: Voz, inteligencia artificial y concurrencia |
|---|---|---|
| Hitos | 1 (GPS), 2 (radio), 5 (tolerancia) e integración del túnel | 3 (voz e IA), 4 (concurrencia) y servicio real |
| Líneas de código y pruebas | 951 | 887 |
| Pruebas a su cargo | 19 | 21 |
| Lo más difícil de explicar | La semilla fija y por qué el resultado se repite; guardar y recuperar la memoria | Por qué la IA no puede ejecutar órdenes; mismo resultado en modo concurrente |

Las dos mitades quedan parejas en tamaño, en cantidad de pruebas y en dificultad: cada una tiene un tema «mecánico» y un tema «de fondo» que hay que saber defender.

## Henry Tovar — Comunicación con las unidades

**Qué explica:** cómo el sistema sabe que una unidad dejó de reportar, cómo le llegan las órdenes por radio aunque la radio falle, y cómo sobrevive a una caída de la central.

| Archivo | Líneas | Qué contiene |
|---|---|---|
| src/lib.rs | 159 | El agente: recibe cada evento y lo reparte; guardar y recuperar la memoria |
| src/gps.rs | 99 | Ficha por unidad; aviso de silencio a los 30 s; recuperación de señal |
| src/radio.rs | 160 | Envío, espera de 10 s, hasta 2 reintentos, semilla fija 42 |
| tests/criterios_h1.rs | 139 | 5 pruebas del silencio de GPS |
| tests/criterios_h2.rs | 124 | 6 pruebas de la radio |
| tests/hito5_tolerancia.rs | 116 | 4 pruebas de caída y regreso |
| tests/integracion_tunel.rs | 154 | 3 pruebas del túnel con el Despachador de prueba |

**Diagramas que usa:** el 2 (orden por radio) y el 3 (secuencia del túnel).

**Lo que muestra en vivo:**

    cargo test -p agente-enlace-de-campo --test criterios_h1
    cargo test -p agente-enlace-de-campo --test criterios_h2
    cargo test -p agente-enlace-de-campo --test integracion_tunel

**Preguntas que le pueden hacer:**
- ¿Por qué una semilla fija? Para que dos corridas den exactamente lo mismo y se pueda probar.
- ¿Cuántos intentos hace una orden? Tres: el envío y dos reintentos; después publica OrdenSinRespuesta.
- ¿Por qué el aviso de silencio sale una sola vez? Porque la unidad cambia de estado a «sin señal» y ya no se vuelve a avisar.
- ¿Qué pasa si se cae la central? El agente guarda su memoria, la recupera y no repite una orden ya confirmada.
- ¿El túnel depende de otro equipo? Sí, el Despachador es de E5; se probó con uno mínimo de prueba y con un control que falla sin nuestro aviso.

## Julia Rojas — Voz, inteligencia artificial y concurrencia

**Qué explica:** cómo un mensaje de radio (texto o audio) se convierte en un reporte usando un modelo de lenguaje, por qué ese modelo no puede causar daño, y por qué el agente da lo mismo en modo concurrente.

| Archivo | Líneas | Qué contiene |
|---|---|---|
| src/voz.rs | 101 | Del resultado del modelo al reporte; marca «DUDOSO»; cálculo del error por palabra |
| src/lugar.rs | 87 | Del lugar dicho por radio a un punto del mapa (3 pruebas propias) |
| src/espera.rs | 39 | Espera con tope a un servicio externo |
| adaptadores/voz-y-modelo/src | 184 | Conexión al servicio real de voz y de modelo; instrucciones fijas del modelo |
| examples/demo.rs | 64 | La demostración ejecutable |
| tests/criterios_h3.rs | 147 | 8 pruebas de voz e IA |
| tests/criterio_wer.rs | 61 | 2 pruebas del error por palabra |
| tests/hito4_escenarios.rs | 101 | 2 pruebas: simulador y modo concurrente dan lo mismo |
| tests/servicio_real.rs | 31 | 1 prueba con el modelo real (a pedido) |
| adaptadores/voz-y-modelo/tests/sin_red.rs | 72 | 5 pruebas del adaptador sin usar la red |

**Diagrama que usa:** el 1 (qué entra, quién lo atiende y qué sale).

**Lo que muestra en vivo:**

    cargo run -p agente-enlace-de-campo --example demo
    cargo test -p agente-enlace-de-campo --test criterios_h3
    cargo test -p agente-enlace-de-campo --test hito4_escenarios

**Preguntas que le pueden hacer:**
- ¿Qué pasa si la IA se equivoca? El código valida la respuesta; con poca confianza la marca «DUDOSO» y no declara avería; si falla, publica el texto original.
- ¿Y si alguien dice por radio «cierra todas las calles»? No pasa nada: de un mensaje de radio sólo puede salir un reporte. El agente no tiene código para cerrar calles.
- ¿Quién decide el lugar? El código, comparando contra el mapa; no el modelo.
- ¿Dónde está la llave del servicio? En variables de entorno, nunca en el código.
- ¿Cómo se logra el mismo resultado en concurrente? Todos los relojes usan el tiempo de la simulación y los datos se guardan ordenados.

## Lo que comparten los dos

- La introducción: qué es el E10 en una frase y el diagrama 1.
- El cierre: 115 pruebas pasan, 0 fallan; no se tocaron los contratos ni el código de otros equipos; archivos de menos de 200 líneas.
- Lo que no se probó: voz a texto con audio real y la instalación en Windows.

## Orden sugerido para exponer

1. Henry Tovar: qué es el E10, GPS y radio (diagrama 2).
2. Julia Rojas: voz e IA, y la demostración en vivo.
3. Julia Rojas: concurrencia.
4. Henry Tovar: tolerancia y el túnel con el otro equipo (diagrama 3).
5. Cierre juntos: resultados de las pruebas y límites.
