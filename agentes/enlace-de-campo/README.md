# E10 · Enlace de campo

El canal entre la central y las unidades en la calle. Especificación: docs/agentes/E10-enlace-de-campo.md.

## Qué hace

1. **Silencio de GPS.** Lleva una ficha por unidad (Conectada, SinSenal, Averiada). Si una unidad pasa más de silencio_max_s segundos sin reportar posición, publica UnidadSinSenal una sola vez. Cuando vuelve a reportar, publica SenalRecuperada. Una unidad averiada deja de vigilarse.
2. **Radio.** Cada asignación se transmite a la unidad por una radio simulada con pérdida y retraso. Se espera el acuse confirmacion_max_s segundos; sin acuse se reintenta hasta reintentos_max veces. Termina en OrdenConfirmada o en OrdenSinRespuesta. Si la asignación pertenece a un plan, espera a que el plan se apruebe.
3. **Voz y mensajes de radio.** El audio pasa por voz a texto y el texto por un modelo de lenguaje, que devuelve un borrador. El código valida ese borrador, resuelve el lugar contra el mapa y publica un ReporteDeCampo. Con confianza baja lo marca «DUDOSO:» y no declara avería. Si el modelo falla, publica un reporte Otro con el texto original.
4. **Concurrencia.** El mismo agente corre en el simulador y en el ejecutor tokio del núcleo y da los mismos eventos. Todos sus relojes usan el tiempo de la simulación.
5. **Tolerancia.** No depende de la central para seguir vigilando y cerrando órdenes pendientes. Puede guardar su memoria y recuperarla tras una caída, y no repite una orden que ya fue confirmada.

## Archivos

| Archivo | Responsabilidad |
|---|---|
| src/lib.rs | El agente: reparte cada evento, guarda y recupera la memoria |
| src/gps.rs | Fichas por unidad y silencio de GPS |
| src/radio.rs | Órdenes, pérdida, acuse, reintentos y semilla |
| src/voz.rs | Del borrador del modelo al ReporteDeCampo; cálculo del WER |
| src/lugar.rs | De un lugar dicho por radio a un nodo del mapa |
| src/espera.rs | Espera con tope a un servicio externo |
| adaptadores/voz-y-modelo | Servicio real de voz a texto y modelo (API compatible con OpenAI) |

Todos los archivos tienen menos de 200 líneas. No se modificó el crate de contratos ni ningún otro agente.

## Decisiones de diseño

- **Semilla fija.** SEMILLA_RADIO = 42, en src/radio.rs. Cada sorteo depende solo de la semilla, de la orden (unidad e incidente) y de cuántos sorteos lleva esa orden. No depende del reloj del sistema ni del orden en que llegan las unidades, así que dos corridas dan exactamente lo mismo.
- **Reintentos.** reintentos_max = 2 significa dos reintentos después del primer envío: tres intentos en total. Con los valores por defecto: envío a los 10 s, reintentos a los 20 y 30 s, y OrdenSinRespuesta a los 40 s con intentos = 3.
- **Retraso del acuse.** Entre 0 y la mitad de la espera máxima. El documento pide latencia pero no fija un valor.
- **Orden estable.** Las fichas y las órdenes se guardan ordenadas (BTreeMap), para que los eventos de un mismo tick salgan siempre en el mismo orden.
- **El modelo solo clasifica.** Del mensaje de una unidad solo pueden salir un ReporteDeCampo y, si corresponde, un UnidadAveriada. El agente no tiene código que cierre calles ni que despache, así que una instrucción embebida en el mensaje no puede producir otra cosa.
- **El lugar lo resuelve el código.** Se comparan nombres normalizados (sin tildes, sin «Av.»). Primero el nombre exacto, después un nombre que contenga el lugar; ante varios candidatos gana el nodo de menor id.
- **Salida inválida.** Si la confianza no está entre 0 y 1 o el detalle viene vacío, no se publica nada. Si el modelo no responde o devuelve algo que no cumple el tipo, se publica un reporte Otro con confianza 0 y el texto original.
- **Mejoras opcionales.** No se implementaron; con enlace.mejoras encendido o apagado la salida es la misma.

## Cómo se prueba

    cargo test -p agente-enlace-de-campo
    cargo test -p lima-adaptadores-voz-y-modelo
    cargo run -p agente-enlace-de-campo --example demo

| Prueba | Qué cubre |
|---|---|
| tests/criterios_h1.rs | Silencio de GPS |
| tests/criterios_h2.rs | Radio: sin pérdida, pérdida total, plan, repetidos, misma semilla |
| tests/criterios_h3.rs | Avería, dudoso, salida inválida, fallo del modelo, instrucción embebida, audio |
| tests/criterio_wer.rs | WER de 10 mensajes con la voz a texto grabada |
| tests/hito4_escenarios.rs | Mismos eventos en el simulador y en tokio; los dos escenarios del E10 |
| tests/hito5_tolerancia.rs | Caída y regreso sin cambiar el resultado; no repetir lo confirmado |
| tests/servicio_real.rs | Única prueba que llama al servicio real (marcada para correr a pedido) |

## Servicio real

La llave nunca va en el código ni en el repo. Se pasa por variables de entorno:

    RADIO_API_KEY       llave del servicio (obligatoria)
    RADIO_API_BASE      por defecto https://api.groq.com/openai/v1
    RADIO_MODELO_VOZ    por defecto whisper-large-v3-turbo
    RADIO_MODELO_TEXTO  por defecto llama-3.3-70b-versatile

Con la llave definida:

    cargo test -p agente-enlace-de-campo --test servicio_real -- --ignored
    cargo run -p agente-enlace-de-campo --example demo

## Límites conocidos

- El criterio «ambulancia en túnel» completo incluye que el Despachador proponga otra unidad. El Despachador real es de E5 y aún no existe; la prueba tests/integracion_tunel.rs cumple los cuatro esperados del escenario con un Despachador mínimo de prueba, y un control muestra que sin el aviso de E10 nadie reasigna. Falta repetirlo con el Despachador real cuando E5 lo entregue.
- El WER se mide con transcripciones grabadas. Medirlo con audio real requiere los archivos de audio del curso y la llave del servicio.
- Las llamadas al servicio real son bloqueantes y tienen un tope de 15 segundos.
