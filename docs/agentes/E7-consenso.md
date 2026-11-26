# E7 · Consenso

Crate: `agentes/consenso` (`agente-consenso`). Puerto: —.

## Qué hace

Mantiene un estado de despacho consistente entre nodos aunque alguno falle: reasigna cuando una unidad se avería y acuerda quién atiende un incidente en el límite entre distritos, incluido el cruce del serenazgo por urgencia.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `UnidadAveriada` | `{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}` |
| `PlanAprobado` | `{"ev":"PlanAprobado","plan_id":1}` |
| `SolicitudCruce` | `{"ev":"SolicitudCruce","unidad":"U-1","de":"Surco","a":"San Borja","incidente":"INC-1","urgencia":true}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `CruceAcordado` | `{"ev":"CruceAcordado","unidad":"U-1","de":"Surco","a":"San Borja","incidente":"INC-1","termino":1}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- reglas.permitir_cruce_distrito

## Algoritmo

Raft propio: elección de líder, replicación de log y compromiso por mayoría (Ongaro y Ousterhout, 2014). `openraft` solo como lectura de referencia. Los eventos internos `LiderElegido` y `EntradaConfirmada` no viajan por el bus de dominio.

## Entrada y salida de ejemplo

Entrada:

```text
{"cmd":"Asignar","incidente":"INC-017","unidad":"AMB-02"}  luego  {"ev":"UnidadAveriada","unidad":"AMB-02","causa":"motor"}
```

Salida:

```text
{"ev":"UnidadAsignada","unidad":"AMB-05","incidente":"INC-017"}  y  {"ev":"CruceAcordado","unidad":"SER-02","de":"Surco","a":"San Borja","incidente":"INC-031","termino":3}
```

## Criterios de aceptación

- A lo más un líder por término en 1000 ejecuciones con semilla.
- Nuevo líder en menos de 2 s simulados tras caer el actual.
- Ninguna entrada confirmada se pierde.
- Con partición 3–2 solo la mayoría confirma.
- Un cruce sin `urgencia` no se acuerda.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`; E4 y E5 son sus clientes.
- Falsos para probar solo: —

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Diseño del log de eventos |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Raft completo |

## Fuera de alcance

Paxos completo y cambios dinámicos de membresía.

## Sustento

Raft se justifica por fallas de flota y de nodos, no por una norma.

## Cómo empezar

1. `cargo test -p agente-consenso`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/consenso/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
