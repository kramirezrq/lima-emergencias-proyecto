# Hito 4 · Concurrencia

Semana: Clase nueva. Responsable: Equipos.

## Objetivo

Cada agente corre sobre `tokio` con canales y la consola Águila muestra el mapa.

## Qué entrega cada equipo

| Equipo | Agente | Entrega |
|---|---|---|
| E1 | [Ambulancia](../agentes/E1-ambulancia.md) | Agente en `tokio` con canales |
| E2 | [Bomberos](../agentes/E2-bomberos.md) | Agente en `tokio` con canales |
| E3 | [Policía](../agentes/E3-policia.md) | Agente en `tokio` con canales |
| E3 | [Infraestructura](../agentes/E3-infraestructura.md) | Agente en `tokio` con canales |
| E4 | [Serenazgo](../agentes/E4-serenazgo.md) | Agente en `tokio` con canales |
| E4 | [Cobertura](../agentes/E4-cobertura.md) | Agente en `tokio` con canales |
| E6 | [Triaje](../agentes/E6-triaje.md) | Agente en `tokio` con canales |
| E7 | [Consenso](../agentes/E7-consenso.md) | Agente en `tokio` con canales |
| E8 | [Comandante (Águila)](../agentes/E8-comandante.md) | Águila con mapa |
| E9 | [Clínicas](../agentes/E9-clinicas.md) | Agente en `tokio` con canales |
| E10 | [Enlace de campo](../agentes/E10-enlace-de-campo.md) | Agente en `tokio` con canales y temporizadores |

## Qué prepara el núcleo para este hito

- Ejecutor `tokio` de referencia en `adaptadores/canales-tokio` (ya existe; es una base mínima, no una solución final):
  - Hace: corre cada `Box<dyn Agente + Send>` en su tarea con bandeja `mpsc` acotada; un bus registra y entrega los mensajes con el mismo `t` y `origen` que el simulador; el reloj es virtual (el ejecutor emite los ticks y no pasa al siguiente instante hasta que todos los agentes terminan el actual); apaga sin tareas ni `Sender` colgados; `ordenar_canonico` ordena el registro por `t` y luego por una clave estable para compararlo con el del simulador.
  - Prueba: los 2 escenarios dorados que corren con falsos dan los mismos eventos (como multiconjunto) que el simulador; hay pruebas de apagado limpio y de no perder 5 000 mensajes con bandeja pequeña.
  - No hace (queda para los equipos): `escucha` se evalúa dentro de la tarea de cada agente, no en el bus; avanza instante a instante (sin paralelismo real dentro de un mismo `t`); no hay temporizadores propios de E10 (usan `al_tick` con el tiempo del contexto); no hay reintentos, supervisión ni reinicio de agentes caídos; no está conectado a Águila; los 13 escenarios que requieren agentes reales siguen pendientes de sus equipos; no cubre tiempo real ni redes con latencia.
- Águila base de escritorio (Tauri + MapLibre) en `adaptadores/aguila-tauri`, ya entregada en el Hito 0; en este hito sustituye su reproductor por el ejecutor `tokio`. Opcional: `adaptadores/aguila-axum` (WebSocket) si hace falta acceso remoto

## Se cierra cuando

- Los escenarios dorados dan los mismos resultados en el simulador y en el ejecutor `tokio`.
- Águila muestra unidades y calles cerradas en tiempo real.
- E10: los temporizadores de silencio y de acuse corren con tiempo del simulador, no con el reloj del sistema, para que el resultado sea reproducible.
- Sin bloqueos ni pérdida de mensajes en una corrida larga.

## Riesgos y dependencias

- Pasar de síncrono a concurrente cambia el orden de los mensajes: las pruebas no deben depender del orden entre agentes.
