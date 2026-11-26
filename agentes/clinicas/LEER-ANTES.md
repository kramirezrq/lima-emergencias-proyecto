# E9 · Clínicas: leer antes de escribir

Cuatro ejercicios cortos para entender E9 en unos 15 minutos antes de tocar el código.
El diseño completo está en `docs/agentes/E9-clinicas.md` y en el documento de diseño del equipo.

## Mapa del crate

| Capa | Archivos | Qué hace |
|---|---|---|
| Adaptador | `agente.rs`, `salida.rs` | `impl Agente`: traduce eventos a reglas y arma `CamasDisponibles` |
| Reglas | `atencion.rs`, `reservas.rs`, `derivacion.rs`, `espera.rs`, `unidades.rs`, `recuperacion.rs` | Reservar, derivar, esperar, liberar, recuperar |
| Base | `camas.rs`, `red.rs`, `tiempos.rs`, `politica.rs`, `error.rs` | Camas atómicas, red de clínicas, Dijkstra, plazos, errores |

Todo pedido de cama termina en **reservar**, **derivar** o **esperar**. No existe el rechazo (Ley 27604).

## 1. Predecir

Abre `escenarios/ultima_uci_dos_ambulancias.json`. CLI-03 tiene 1 UCI y CLI-05 tiene 2.
Dos ambulancias piden UCI en CLI-03 en el mismo instante (t = 20) y AMB-02 repite a los 30 s.

Antes de correr nada, escribe en papel:

1. ¿Qué eventos publica E9 a los 0 s?
2. ¿Quién se queda con `UCI-1` de CLI-03? ¿Por qué no es al azar?
3. ¿Qué pasa con AMB-02 a los 20 s? ¿Y a los 30 s?
4. ¿Cuántas `CamaReservada` hay en total?

## 2. Trazar

```text
RUST_LOG=agente_clinicas=info cargo run -p agente-clinicas --example traza
```

Compara con lo que predijiste. Sigue al paciente `INC-302/AMB-02` en la traza: la línea
`derivado con cama retenida` (20 s) y la línea `retención confirmada` (30 s).
Salida esperada (resumida):

```text
 INFO cama tomada paciente=INC-301/AMB-01 clinica=CLI-03 cama=UCI-1 estado=Reservada { vence_s: 1820.0 }
 INFO cama tomada paciente=INC-302/AMB-02 clinica=CLI-05 cama=UCI-1 estado=Retenida { vence_s: 620.0 }
 INFO derivado con cama retenida paciente=INC-302/AMB-02 de=CLI-03 a=CLI-05 cama=UCI-1
 INFO retención confirmada paciente=INC-302/AMB-02 clinica=CLI-05 cama=UCI-1
```

Luego corre el otro dorado y busca el `WARN` de la lista de espera y la cama que llega a los 1 820 s:

```text
RUST_LOG=agente_clinicas=info cargo run -p agente-clinicas --example traza -- red_llena_riesgo_vital_espera
```

## 3. Romper

`camas.rs` tiene una versión ingenua de `tomar` (lee y después escribe) solo para este ejercicio:

```text
cargo test -p agente-clinicas --features ingenuo --test concurrencia -- --nocapture
```

La prueba `la_version_ingenua_reserva_camas_dos_veces` cuenta cuántas veces 2 o más hilos se
llevaron la misma cama (en nuestra máquina, unas 345 de 500 corridas). Explica con tus palabras por qué
`compare_exchange` no tiene ese problema y la versión ingenua sí.

Segundo intento de romper: en `derivacion.rs` borra el `.filter(|c| !visitadas.contains(&c.id))` y corre
`cargo test -p agente-clinicas --test criterios`. ¿Qué criterio falla y por qué?

## 4. Modificar

En una rama local, sin subirla:

1. Cambia el desempate de `RedDeClinicas::por_cercania` para que gane el `id` mayor. ¿Qué prueba
   se rompe? ¿Por qué importa el desempate para el determinismo?
2. Intenta agregar una cuarta especialidad (por ejemplo, pediatría). ¿Qué archivos de E9 cambian?
   ¿Por qué no puedes terminar sin pedirle un cambio al profesor en `lima-contratos`?

## Comandos

```text
cargo test -p agente-clinicas                     # todas las pruebas
cargo clippy -p agente-clinicas --all-targets -- -D warnings
cargo fmt -p agente-clinicas
```
