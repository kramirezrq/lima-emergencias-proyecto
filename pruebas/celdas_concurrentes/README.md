# Pruebas de las celdas concurrentes integradas

Paquete independiente. Desde la raíz, con dependencias ya disponibles:

```sh
cargo test --locked --offline --manifest-path pruebas/celdas_concurrentes/Cargo.toml
```

Se conservaron las pruebas aceptadas, cambiando únicamente rutas Cargo e
include_str por la reubicación. Las tres celdas H4 usan actores reales.

## Alcance histórico de este banco, no de toda Policía H5

**En este banco concreto** el productor de cierres es Infraestructura, no Policía.
Su resultado parcial de H5 no acredita publicación propia de Policía y no se
reescribe como si la midiera. No prueba red física, Raft ni clic humano.

La integración vigente añade, en un banco distinto, el productor Policía real:
[publicación y réplicas propias](../../agentes/policia/PUBLICACION_REPLICAS.md),
con pruebas en `agentes/policia/tests/replica_publicacion.rs` y
`replica_estado.rs`. Desde raíz:

```sh
cargo test --locked -p agente-policia --test replica_publicacion
```

Ese banco comprueba cinco réplicas del producto, 5.003 eventos por cruce y el
control negativo del receptor anterior (cero recibidos). El alcance sigue siendo
bus local: no acredita Raft, red física, persistencia durable o interfaz.
Consultar [estado final y reservas](../../docs/ESTADO_FINAL.md).
