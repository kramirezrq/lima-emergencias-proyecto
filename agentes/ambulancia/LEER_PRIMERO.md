# E1 Ambulancia

Desde la raíz del repositorio:

```powershell
cargo test -p agente-ambulancia
cargo run -p agente-ambulancia --example demo -- agentes/ambulancia/escenarios/e1_traslado.json
cargo run -p agente-ambulancia --example demo -- agentes/ambulancia/escenarios/e1_cierre.json
cargo run -p agente-ambulancia --example demo -- agentes/ambulancia/escenarios/e1_sin_camas.json
```

La demo usa E9 y médico regulador simulados. La implementación real de E9 debe elegir una clínica por solicitud, conservar solicitudes pendientes cuando falta cupo, evitar reservas duplicadas y gestionar liberación/cancelación. `Derivacion` carece de identificador de incidente. La respuesta que E1 usa es `CamaReservada`. El médico regulador está simulado dentro de la ambulancia: acepta solo la clínica que reservó E9, así el traslado se completa en cualquier integración. Con `Ambulancia::con_confirmacion_manual()` hace falta llamar a `confirmar_destino` (para una persona o una prueba).

Si la asignación llega antes que `IncidenteReportado`, la ambulancia la guarda y la atiende cuando llega el reporte. Una asignación sin tipo de ambulancia se atiende igual, con una advertencia en tracing. Un `PlanInvalidado` libera a la ambulancia, pero una averiada sigue averiada. Para registrar la flota, `Ambulancia::flota(&unidades)` crea una ambulancia por cada unidad del escenario. El coordinador debe configurar ticks de 5 s, conservar su orden y publicar planes aprobados. El campo destino de UnidadAsignada es orientativo; la reserva correlacionada y la confirmación médica determinan el traslado.

El agente no usa `tokio` ni `petgraph`: depende solo de `lima-contratos`, como pide el README. `petgraph` queda en `dev-dependencies` como oráculo de las pruebas. Para correr sobre canales sirve el ejecutor del profesor (`adaptadores/canales-tokio`), que acepta cualquier `Box<dyn Agente + Send>`; una prueba confirma que `Ambulancia` es `Send`. La prueba de caída de central cubre el estado local con ticks activos. La recuperación de canales y central requiere integración con E7.

Los escenarios dorados de E1 están en `agentes/ambulancia/escenarios/` (formato del profesor, con resultados esperados) y `tests/escenarios.rs` los corre con el `Simulador`. No están en la carpeta `escenarios/` de la raíz porque las pruebas del profesor exigen exactamente 15 allí.

La política gravedad 5 -> UCI y resto -> EMERG es una propuesta de simulación que debe acordarse con E9. Riesgo vital se propone desde gravedad 4.

Ver el Word entregado para el paso a paso, el código explicado, el informe de dos páginas y el guion de exposición. Se verificaron dieciocho pruebas, incluyendo 100 casos de comparación de A* con petgraph. El escenario del profesor de cuatro ambulancias y cuatro emergencias corre con E5, E6 y E8 simulados: `DespachadorSimulado` y `ComandanteSimulado` están en `simulador/src/` y E6 es `TriajeFalso` de `falsos/`. Falta probarlo con los agentes reales de esos equipos.
