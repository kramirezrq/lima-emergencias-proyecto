# Bomberos

Estado del agente y decisión de excepción de cierres:
[Integración E2](../../docs/E2/INTEGRACION_AGENTE.md).

Se configura con flota e incidentes explícitos. El constructor devuelve una
instancia por unidad más el observador de déficit: registrar todas. El modo
nominal aplica la indisponibilidad sembrada; el modo disponible no la duplica.
Sin configuración no se inventan flota, incidentes o posiciones.

El contrato de eventos queda intacto. Las APIs locales de registro, cierre de
lote vacío y fin de atención permiten al controlador aportar datos que los
mensajes existentes no traen. No hay nueva interfaz ni aprobación automática.
