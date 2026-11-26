# Admisión: texto o voz a incidente geolocalizado

La entrada de E8 es una llamada del controlador, no un evento de radio. `manejar` no escucha eventos; `al_tick` publica los resultados pendientes una vez. No se cambia `lima-contratos` ni se introduce una aprobación automática.

## Entradas

- `recibir_texto_localizado`: texto transcrito, principal/alternativa y catálogo confirmados.
- `recibir_audio_localizado`: valida WAV, invoca el puerto de voz y recorre el mismo núcleo de texto.
- `recibir_audio`: mantiene la firma anterior, pero ahora usa el catálogo de puntos nombrados y etiquetados del mapa. Sus tres intentos usan el extractor suministrado; para proveedores distintos hay que usar la entrada localizada.
- `admitir_borrador`: sólo para un borrador confirmado por el operador. Valida nodo existente, distrito y doctrina; no es una prueba de geocodificación ni la entrada para un LLM sin confirmar.

Una llamada falsa se marca explícitamente por el operador antes de invocar servicios. No hay detector automático de fraude. Éxito consume el ID y encola `IncidenteReportado`; un fallo de extracción tras tres solicitudes encola `LlamadaDescartada` con pedido de repetir, sin consumir el ID. El controlador puede volver a presentar la llamada corregida.

## Ubicación independiente del modelo

`CatalogoVias::nuevo(mapa, direcciones)` recibe correspondencias confirmadas `DireccionConocida { via, distrito, nodo }`. Los nodos deben existir una sola vez y los distritos estar en el mapa. Se normalizan mayúsculas, acentos y separadores. Alias distintos se registran expresamente; no hay aproximación por parecido.

Una vía/distrito con dos nodos es ambigua y pide precisión, aunque el modelo seleccione uno. Si el modelo devuelve un nodo diferente del confirmado, se rechaza. Si devuelve `null`, una vía inequívoca sí puede resolverse; sólo el borrador ya localizado se convierte en incidente. Una vía desconocida con un número de nodo existente también se rechaza.

`CatalogoVias::desde_mapa` sólo usa nodos con nombre y etiqueta de distrito en ese mismo punto. No extrapola fronteras a partir de seis zonas. El mapa de Surco del repositorio no trae nombres de calles: necesita un catálogo confirmado, no un nodo inventado ni una consulta a un geocodificador externo. El ejemplo ejecutable usa el mapa pequeño y sus puntos nombrados, como «Av. Primavera 2».

## Modelos y voz

`ExtractorHttp` acepta configuración explícita de una API compatible con `chat/completions`. `Extractores` selecciona el principal en la primera solicitud y la alternativa en las dos siguientes si falla transporte, JSON, semántica o ubicación. Son **tres peticiones en total**, no tres por proveedor. La respuesta JSON no admite campos ajenos al borrador. El modelo no controla ID, distrito, demanda o despachos.

`TranscriptorHttp` implementa `audio/transcriptions` multipart para Whisper `whisper-large-v3-turbo`. `MotorVoz::ParakeetLocal` exige un endpoint local compatible con ese protocolo y el modelo `nvidia/parakeet-tdt-0.6b-v3`; no instala ni presupone ese servidor. `VozConAlternativa` permite un segundo motor tras fallo o transcripción vacía/excesiva. Se valida WAV PCM mono16kHz16bits,5–20s, máximo2MiB antes de enviar nada.

HTTPS o HTTP loopback, sin redirecciones ni credenciales dentro de URL. Claves sólo en cabecera/memoria, sin Debug. Respuestas máximo16KiB; texto máximo8192bytes. Cada petición tiene timeout15s. Con dos intentos ASR y tres de modelo pueden transcurrir unos75s más sobrecarga; no es un plazo global ni cancelación de la operación. El cliente bloqueante debe ejecutarse en un controlador fuera del bucle del simulador y de la interfaz.

El proveedor requerido por el curso sigue siendo Muse Spark, con Muse Glimmer como alternativa del documento. Las pruebas HTTP locales sólo acreditan transporte y dominio; no acreditan esos proveedores. Sin configuración autorizada se declara pendiente, no se cambia el requisito por otro modelo.

## Ejecutables y pruebas

`cargo run --locked -p agente-admision --example llamada_texto -- ID Surco` lee texto sintético de stdin. Requiere las variables `ADMISION_MODEL_BASE`, `_KEY`, `_NAME` y `ADMISION_ALT_BASE`, `_KEY`, `_NAME`; no imprime claves. Emite sólo los eventos validados. No invoca ASR ni autoaprueba un plan.

`cargo run --locked -p agente-admision --example medir_wer -- corpus/manifest.json` exige **20 audios distintos con referencia humana/simulada** en un manifest de objetos `{ "id": "audio-01", "wav": "audio-01.wav", "referencia": "texto de referencia" }`. Las rutas de WAV son relativas al corpus; no puede escapar de esa raíz. Exige `ADMISION_ASR_BASE`, `_KEY` y `_MOTOR` (`whisper` o `parakeet`). Para Groq la base documentada es `https://api.groq.com/openai/v1`. No activa cuentas ni genera audios. Si falta el manifest o no tiene20 casos, falla antes de llamar al servicio.

El medidor imprime ID y WER de cada audio, sin transcripciones ni credenciales. El criterio implementado exige≤15% en cada uno de los20 y muestra cada resultado; es más estricto que un promedio agregado. Compilar el medidor o probar WER con pares de texto no acredita un corpus acústico. Sin corpus y motor habilitado, H2 permanece pendiente.

Pruebas ordinarias: `cargo test --locked -p agente-admision --all-targets`. Composición E8/E5 con agentes reales: `cargo test --locked --manifest-path pruebas/admision_localizada/Cargo.toml`. Los puertos de modelo/voz de los ensayos ordinarios son dobles explícitos; no se generan órdenes, GPS o incidentes desde el banco. E8 produce el incidente y E5 sólo propone: sin aprobación no asigna unidades.
