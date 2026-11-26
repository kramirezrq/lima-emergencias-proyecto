# E1 y E9: destino con cama confirmada

El ejecutable de prueba está en `pruebas/ambulancia_clinicas_reales`. Registra E1,
E9 y E5 reales. La entrada de escenario es sólo IncidenteReportado: no se
inyectan UnidadAsignada, UnidadEn, ReservaSolicitud o CamaReservada. E5 produce
las órdenes tras el ComandanteSimulado explícito. La segunda ambulancia conserva
la reserva mínima de doctrina. El regulador médico automático de E1 es simulado.
No se acredita la aprobación humana ni una interfaz de pantalla.

## Protocolo

E1 llega al incidente y solicita cama. E9 reserva directamente, o deriva con una
cama Retenida. Una derivación entre clínicas conocidas y distintas del mapa
motiva que E1, únicamente si está esperando sin reserva, reitere su propio pedido.
La derivación no identifica paciente: E1 no adopta su destino ni fabrica una cama.
E9 confirma por incidente el pedido idempotente. Una cama sólo anunciada como
libre no equivale a CamaReservada. Señales desconocidas/reflexivas no provocan
reconsulta. Las instancias libres o con reserva tampoco reconsultan.

La matriz real incluye control directo, derivación, registro inverso, ausencia
E9, ausencia de aprobador y señal desconocida. Las sondas sólo observan; no
cambian ni sintetizan salidas de agentes. Se exige la transición observada por
E9 Retenida/Reservada/Ocupada/Libre, y CamasDisponibles republicado al liberar.

## Escenario y ejecución

`pruebas/ambulancia_clinicas_reales/escenarios/ambulancia_clinicas_reales.json`
usa el mapa de ejemplo sin modificar: incidente médico en nodo8, CLI-03 sinUCI
y CLI-05 con unaUCI. El caso directo cambia explícitamente el cupo inicial de
CLI-03 como control. El regulador y los plazos son de simulación: estancia30s,
retención600s y espera de llegada1800s, no tiempos clínicos reales.

```sh
cargo test --locked --manifest-path pruebas/ambulancia_clinicas_reales/Cargo.toml --test flujo -- --nocapture
cargo run --locked --manifest-path pruebas/ambulancia_clinicas_reales/Cargo.toml --example escenario
```

Ejecutar en la máquina de compilación con el candado y guarda acordados. El
paquete tiene lock propio y ninguna dependencia entre agentes se añadió al
producto. No usar `cargo fmt --all` en el banco si se exige conservar byte a byte
las dependencias locales: también las reformatea. El formato del banco se hace
sin `--all`, y el del producto sólo sobre los archivos cambiados.

El escenario queda aislado en su paquete, sin alterar los15casos dorados del
profesor. Esto no conecta todavía el shell de Águila ni demuestra H4/H5 global,
replicación, liberación de la reserva privada de E5 o pacientes reales. El cambio
requiere aceptación independiente y el flujo de revisión antes de entrega final.
