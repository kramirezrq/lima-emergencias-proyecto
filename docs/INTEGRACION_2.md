# Integración 2 — CORTE HISTÓRICO (no es el estado final)

> **Referencia histórica anterior a las integraciones 3 y 4**, código `d031506f11f05603e39b5bcbb3d144dac381452e`. Las exclusiones y límites que siguen describen aquel corte, no la entrega vigente. Consultar el [estado final, sus reservas y lo pendiente](ESTADO_FINAL.md).

Base E5 con E10 radio local y E6 Triaje aproximado; se añaden E2 Bomberos y
E8 Admisión. Se conservan contratos, doctrina, simulador y las15entradas doradas
del profesor. No hay push ni servicios nuevos en este corte.

E4nuevo no se incluye: aunque el control de asignación aprobada ya funciona,
un contraejemplo con orden sin ruta deja una patrulla reservada en Serenazgo
pero libre en Cobertura. No se mezclan fragmentos de ese candidato rechazado.
E1/E9nuevo y los nuevos bancos de concurrencia quedan fuera de esta rama.

El8/10FIFOuniforme sigue sin acreditarse:0/10mejoras de media simple, frente a
9/10en el ensayo heterogéneo de estimaciones. No son modelos intercambiables;
la cota de utilidad1/2 tampoco es una garantía de latencia clínica.

E8 admite por una API externa y publica desde al_tick; no existe EventoAudio
ni escucha el bus. Su HTTP opcional con mocks no acredita20audiosASR ni Muse
Sparkreal. E10 sí dispone de prueba LLMlocal explícita con el feature
servicio-real; la suite ordinaria no consume cuota ni acredita ese servicio.
Dirección/modelo/clave se suministran por entorno; nunca se incluye una clave.

La pantalla Águila permanece en modo reproductor y la aprobación desde el shell
no está conectada a E5. Esta integración no la presenta como operativa. El plan
de conexión y la aceptación humana en laptop son entregas posteriores.

El comando de comprobación de este corte era `cargo test --locked --workspace`.
Para la entrega vigente, seguir el README y el estado final enlazado arriba. Un
resultado verde de unidad no sustituye las pruebas de uso pendientes.
