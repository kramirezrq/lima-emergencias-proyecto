# Hito 5 · Tolerancia

Semana: 14. Responsable: Equipos.

## Objetivo

El sistema sigue funcionando cuando algo falla, y el plan se aprueba desde Águila.

## Qué entrega cada equipo

| Equipo | Agente | Entrega |
|---|---|---|
| E1 | [Ambulancia](../agentes/E1-ambulancia.md) | Sigue operando si cae la central |
| E2 | [Bomberos](../agentes/E2-bomberos.md) | Reasigna si una unidad se avería |
| E3 | [Policía](../agentes/E3-policia.md) | Publica los cambios a todas las réplicas |
| E3 | [Infraestructura](../agentes/E3-infraestructura.md) | Publica los cambios a todas las réplicas |
| E4 | [Serenazgo](../agentes/E4-serenazgo.md) | Acuerdo en el límite de distritos (con E7) |
| E5 | [Despachador](../agentes/E5-despachador.md) | Plan aprobado desde Águila |
| E6 | [Triaje](../agentes/E6-triaje.md) | Repriorización tras un rechazo |
| E7 | [Consenso](../agentes/E7-consenso.md) | Raft completo |
| E8 | [Comandante (Águila)](../agentes/E8-comandante.md) | Águila con sí / no integrada |
| E9 | [Clínicas](../agentes/E9-clinicas.md) | Recupera las reservas si cae la central |
| E10 | [Enlace de campo](../agentes/E10-enlace-de-campo.md) | Sigue operando si cae la central |

## Qué prepara el núcleo para este hito

- Escenarios de falla: cae el líder, partición 3–2, unidad averiada, cae la central
- Rúbrica del proyecto (paper 50 %, demo 40 %, presentación 10 %)

## Se cierra cuando

- E7: a lo más un líder por término en 1000 ejecuciones; con partición 3–2 solo la mayoría confirma.
- Una unidad averiada se reasigna.
- E9 recupera sus reservas si cae la central.
- E10 conserva el último ping y las órdenes pendientes de acuse si cae la central; al volver no repite una orden ya confirmada.
- El plan solo se ejecuta tras el Sí del Comandante en Águila; un plan invalidado deja de ejecutarse.

## Riesgos y dependencias

- Raft completo es el hito más pesado; E7 debe llegar con el log de eventos bien diseñado desde el hito 1.
