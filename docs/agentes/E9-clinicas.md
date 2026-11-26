# E9 · Clínicas

Crate: `agentes/clinicas` (`agente-clinicas`). Puerto: AlmacenDeCamas.

## Qué hace

Cada hospital o clínica gestiona sus camas por especialidad (UCI, EMERG, GEN), acepta o rechaza reservas y deriva al siguiente centro cuando se llena. No rechaza a quien está en riesgo de vida por pago.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `ReservaSolicitud` | `{"ev":"ReservaSolicitud","unidad":"U-1","incidente":"INC-1","especialidad":"UCI","riesgo_vital":true}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `CamaReservada` | `{"ev":"CamaReservada","clinica":"CLI-1","cama":"UCI-1","incidente":"INC-1"}` |
| `CamasDisponibles` | `{"ev":"CamasDisponibles","clinica":"CLI-1","libres":{"UCI":1,"EMERG":1,"GEN":1}}` |
| `Derivacion` | `{"ev":"Derivacion","de":"CLI-1","a":"CLI-2","motivo":"x"}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- — (las camas vienen del mapa)

## Algoritmo

Reserva atómica: `Mutex` o contadores atómicos por especialidad. Derivación al siguiente centro con cupo por menor tiempo de viaje.

## Entrada y salida de ejemplo

Entrada:

```text
{"ev":"ReservaSolicitud","t":40.0,"unidad":"AMB-02","incidente":"INC-017","especialidad":"UCI","riesgo_vital":true}
```

Salida:

```text
{"ev":"CamaReservada","clinica":"CLI-03","cama":"UCI-2","incidente":"INC-017"}  y  {"ev":"CamasDisponibles","clinica":"CLI-03","libres":{"UCI":0,"EMERG":4,"GEN":10}}
```

## Criterios de aceptación

- 0 camas reservadas dos veces en una prueba concurrente con 8 hilos.
- La derivación termina: visita cada clínica a lo más una vez.
- Con `riesgo_vital` en true nunca hay rechazo por pago, solo derivación por falta de cupo.
- `CamasDisponibles` se republica al liberar una cama.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`; E1, E5 y E6 consumen sus eventos.
- Falsos para probar solo: —

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Modelo de camas y especialidades |
| 9 | Reserva y liberación de camas |
| 10 | Derivación entre clínicas |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Recupera las reservas si cae la central |

## Fuera de alcance

Historia clínica o datos de pacientes reales.

## Sustento

Ley 27604: toda clínica debe atender emergencias con riesgo vital.

## Cómo empezar

1. `cargo test -p agente-clinicas`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/clinicas/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
