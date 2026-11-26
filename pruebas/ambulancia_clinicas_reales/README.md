# Integración E1/E9 con agentes reales

Ejecutar los comandos de `docs/E1/INTEGRACION_CLINICAS_REALES.md`. Son datos
simulados y un banco de composición, no la interfaz de aprobación humana.

`src/sonda.rs` delega sin cambiar los eventos del agente. `src/lib.rs` registra
Ambulancia, Clínicas y Despachador; ComandanteSimulado es explícito. Los controles
sinE9 y sinaprobador impiden acreditar un positivo fabricado. E9 es el único
productor de CamaReservada en el recorrido. La política médica automática es
simulada; no se sustituye por una decisión humana al informar el resultado.
