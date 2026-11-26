# E8 · Admisión

Crate: `agentes/admision` (`agente-admision`). Puerto: TranscriptorDeVoz y ExtractorDeIncidente.

## Qué hace

Convierte la voz de quien llama (el canal de las personas) en un incidente validado: filtra llamadas falsas, geolocaliza, transcribe y extrae los datos con un LLM cuya salida se valida con tipos.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| — | No escucha eventos: su entrada es el audio. |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `LlamadaDescartada` | `{"ev":"LlamadaDescartada","motivo":"falsa"}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- incidentes.* (tipos válidos)
- reglas.nivel_emergencia_max_simulado

## Algoritmo

Voz a texto con Groq `whisper-large-v3-turbo` (plan B local: Parakeet TDT 0.6B v3). Extracción con Muse Spark que devuelve JSON validado contra `IncidenteBorrador`; si es inválido se reintenta hasta 2 veces. WER con la distancia de edición (crate `strsim`). Solo datos simulados.

## Entrada y salida de ejemplo

Entrada:

```text
audio .wav mono 16 kHz de 5 a 20 s: «Hay un incendio en la Av. Primavera, cuadra 20, hay dos heridos»
```

Salida:

```text
{"tipo":"incendio","via":"Av. Primavera 20","nodo":208,"gravedad":4,"nivel_emergencia":1,"heridos":2}  →  `IncidenteReportado`
```

## Criterios de aceptación

- WER ≤ 15 % en 20 audios (umbral propuesto).
- JSON inválido del LLM se reintenta hasta 2 veces y luego se pide repetir.
- Una llamada falsa se descarta sin crear incidente.
- Un borrador sin nodo no llega como incidente.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, el mapa (para ubicar la vía).
- Falsos para probar solo: —

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Reporte a Incidente con reglas |
| 9 | Voz a texto y prueba de 20 audios |
| 10 | Muse Spark validado con tipos |

## Fuera de alcance

Entrenar modelos; datos reales de personas; el audio y los mensajes de radio de las unidades ya despachadas (es de E10, que usa el mismo adaptador de voz a texto y comparte la cuota del LLM).

## Sustento

Datos simulados. El DL 1590 exime de consentimiento el tratamiento de datos de emergencia, pero este proyecto no usa datos reales.

## Cómo empezar

1. `cargo test -p agente-admision`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/admision/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
