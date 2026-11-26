# E8 · Comandante (Águila)

Crate: `agentes/comandante` (`agente-comandante`). Puerto: —.

## Qué hace

Es la parte de E8 que atiende a la persona que supervisa (el canal de las personas, junto con Admisión); el canal de las unidades es de E10. La consola Águila muestra el mapa, el plan propuesto y los botones de aprobar, rechazar o invalidar. El Comandante es el supervisor humano del sistema de IA, no un cargo del Sistema de Comando de Incidentes.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `PlanPropuesto` | `{"ev":"PlanPropuesto","plan_id":1,"asignaciones":[],"flujo":0,"demanda_total":0}` |
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `CalleCerrada` | `{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}` |
| `UnidadSinSenal` (de E10) | `{"ev":"UnidadSinSenal","unidad":"U-1","ultimo_nodo":1,"silencio_s":40.0}` |
| `ReporteDeCampo` (de E10) | `{"ev":"ReporteDeCampo","unidad":"U-1","categoria":"Averia","nodo":1,"detalle":"DUDOSO: falla el motor","confianza":0.4}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `PlanAprobado` | `{"ev":"PlanAprobado","plan_id":1}` |
| `PlanRechazado` | `{"ev":"PlanRechazado","plan_id":1,"motivo":"x"}` |
| `PlanInvalidado` | `{"ev":"PlanInvalidado","plan_id":1,"motivo":"x"}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- reglas.requiere_aprobacion
- reglas.permitir_invalidar_plan_aprobado

## Algoritmo

App de escritorio Tauri 2 con mapa MapLibre GL JS (`adaptadores/aguila-tauri`) sobre el núcleo `adaptadores/aguila-nucleo`, que define el puerto `PuertoComandante` (aprobar, rechazar, invalidar; valida contra la doctrina). El estado de pantalla se deriva de los eventos (`ui/src/estado/derivar.ts`). Sin lógica de negocio en la interfaz. Si H4 o H5 piden acceso remoto, se agrega `adaptadores/aguila-axum` (WebSocket) sobre el mismo núcleo. La lógica del puerto del Comandante es de E8; el profesor entrega el shell, el reducer y el panel del Hito 0.

## Entrada y salida de ejemplo

Entrada:

```text
clic del Comandante sobre `plan_id` 7: aprobar, rechazar o invalidar
```

Salida:

```text
{"ev":"PlanAprobado","plan_id":7}  y más tarde  {"ev":"PlanInvalidado","plan_id":7,"motivo":"vía cortada"}
```

## Criterios de aceptación

- Con `requiere_aprobacion` en true, ningún plan se ejecuta sin aprobación.
- Un plan invalidado deja de ejecutarse.
- El mapa refleja `UnidadEn` y `CalleCerrada`.
- Una unidad sin señal se dibuja distinta y se lista; un `ReporteDeCampo` dudoso se muestra marcado para que el Comandante lo revise.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, E5 (planes).
- Falsos para probar solo: —

## Hitos

| Semana | Entrega |
|---|---|
| Clase nueva | Águila con mapa |
| 14 | Águila con sí / no integrada |

## Fuera de alcance

Calcular planes (es de E5).

## Sustento

DS 115-2025-PCM, art. 28.11: supervisión humana con capacidad de detener, corregir o invalidar decisiones.

## Cómo empezar

1. `cargo test -p agente-comandante`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/comandante/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
