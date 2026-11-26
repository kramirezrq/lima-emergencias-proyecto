# E4 · Serenazgo

Crate: `agentes/serenazgo` (`agente-serenazgo`). Puerto: PlanificadorDeRuta.

## Qué hace

El serenazgo atiende incidentes de su distrito y, ante una urgencia, puede cruzar a un distrito vecino de la misma provincia con un acuerdo de E7. Contiene y avisa a la PNP; no porta armas de fuego.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `CalleCerrada` | `{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}` |
| `CalleReabierta` | `{"ev":"CalleReabierta","arista":1}` |
| `CruceAcordado` | `{"ev":"CruceAcordado","unidad":"U-1","de":"Surco","a":"San Borja","incidente":"INC-1","termino":1}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `UnidadAveriada` | `{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}` |
| `PatrullaAsignada` | `{"ev":"PatrullaAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `NotificarPNP` | `{"ev":"NotificarPNP","incidente":"INC-1","motivo":"x"}` |
| `SolicitudCruce` | `{"ev":"SolicitudCruce","unidad":"U-1","de":"Surco","a":"San Borja","incidente":"INC-1","urgencia":true}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- incidentes.rina.notificar
- reglas.permitir_cruce_distrito.serenazgo

## Algoritmo

A* propio sobre el subgrafo del distrito, ampliado al vecino solo tras un `CruceAcordado`.

## Entrada y salida de ejemplo

Entrada:

```text
{"ev":"IncidenteReportado","t":150.0,"id":"INC-031","tipo":"rina","distrito":"Surco","nodo":95,"gravedad":2,"nivel_emergencia":1}
```

Salida:

```text
{"ev":"NotificarPNP","t":151.0,"incidente":"INC-031","motivo":"riña con heridos"}
```

## Criterios de aceptación

- Toda riña emite `NotificarPNP`.
- La patrulla solo sale de su distrito tras un `CruceAcordado`.
- Un cruce sin urgencia no se solicita.
- Atiende un incidente y deja un hueco de cobertura: lo reporta.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, E3 (cierres), E7 (cruces).
- Falsos para probar solo: — (inyecta `CruceAcordado` desde el escenario)

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Serenazgo en su subgrafo |
| 10 | Cobertura aproximada |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Acuerdo en el límite de distritos (con E7) |

## Fuera de alcance

Intervenir con armas de fuego: contiene y avisa a la PNP (E3).

## Sustento

Ley 31297, art. 14: el serenazgo puede actuar en otros distritos de la misma provincia por urgencia.

## Cómo empezar

1. `cargo test -p agente-serenazgo`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/serenazgo/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
