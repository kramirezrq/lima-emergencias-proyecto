# E2 — integración del agente Bomberos

## Decisión sobre cierres

Los documentos vigentes `docs/agentes/E2-bomberos.md` y
`docs/agentes/E3-infraestructura.md` exceptúan a Bomberos de los cierres.
Se sigue esa regla, que reemplaza el filtro de calles abiertas del avance.
No se cambian los documentos del profesor, los contratos ni el adaptador genérico.

A* sigue siendo propio, con la heurística geográfica calibrada por el mínimo
costo/distancia de **todas las calles utilizables**, incluidas las cerradas.
Se separaron grafo, búsqueda y fachada para respetar las responsabilidades y
límites de longitud. El puerto original y `PlanificadorBomberos` se conservan.
`intentar_ruta` expone errores tipados; el puerto devuelve None si hay error o
no hay camino. Un cierre no es una arista físicamente inexistente: quitar las
aristas sí puede dejar un destino inalcanzable.

Demo esperada: abiertas20s, un cierre20s, ambos accesos cerrados20s; al retirar
las aristas físicas del destino, None. Estas cifras se deben cotejar con la
salida ejecutada, no presentar como medidas sin correrla.

Las dos pruebas heredadas contradictorias se ajustaron a la excepción. El test
de100pares del mapa real se conserva y además cierra una de cada tres calles;
el oráculo genérico se construye sobre una copia que aplica la misma excepción.
No se modifica el mapa original ni se usa petgraph en producción.

## Instancias y datos explícitos

`Bomberos::flota_disponible(unidades, incidentes)` devuelve una instancia por
unidad de tipo Bomberos y un único observador de déficit. Se registran **todas**
en el Simulador. Los IDs de las unidades son `bomberos:<id>`; el observador es
`bomberos`. Las unidades de otros tipos no se convierten en máquinas de Bomberos.

Se conservan las tres suscripciones del profesor. `UnidadAsignada` sólo aporta
IDs, sin ubicación ni código: los incidentes se cargan de las entradas del
escenario o mediante `registrar_incidente` del controlador antes de la orden.
No se leen claves JSON extra ignoradas por serde ni se inventa ese contexto.
Una orden desconocida registra error y no mueve una unidad ficticia.

La orden se considera decisión ya tomada por E5. Bomberos no aprueba planes ni
asigna por su cuenta a las máquinas que sólo están libres. Los recorridos usan
reloj virtual, costos de cada tramo y GPS con distancia restante; estacionado,
el agente conserva un latido menor que el silencio máximo de doctrina.
Cerrar/reabrir una calle no reinicia el viaje.

## Flota nominal y flota ya disponible

`flota_nominal(unidades, incidentes, doctrina, semilla)` aplica la
indisponibilidad una sola vez. Ordena IDs y usa una muestra sin reemplazo con
Fisher–Yates sembrado: round(n*tasa) máquinas quedan fuera. El porcentaje se
aproxima por redondeo en flotas pequeñas; en1000 y30% resultan300 fuera/700 libres.
La semilla elige cuáles, no promete independencia Bernoulli.

`flota_disponible` es para una flota cuyo estado libre ya fue declarado por el
escenario/controlador; no le resta otro30%. Los dos modos no se confunden. El
modelo nominal comunica su indisponibilidad inicial una sola vez mediante
UnidadAveriada con causa que dice expresamente simulada; no afirma una avería
mecánica real. `averiar(causa)` permite una falla explícita del modelo. Falta de
ruta, incidente desconocido o datos inválidos **no** se disfrazan de avería.

## Déficit y ciclo de atención

El observador espera al siguiente tick después de las órdenes, para contar el
lote aceptado, y emite como máximo un Deficit por incidente. `asignadas` cuenta
órdenes efectivamente aceptadas y servicios ya cumplidos, nunca capacidad libre.
La demanda se lee de doctrina: código de incendio o demanda de fuga/rescate.
Cuatro pedidas con tres órdenes aceptadas produce3asignadas/1faltante.

Si no hubo ninguna orden, no se puede inferir del silencio si el reparto terminó:
no hay evento de fin de lote en contratos. El controlador puede llamar
`cerrar_lote(incidente)` después de decidir el reparto vacío; el observador
entonces informa cero asignadas. No es una aprobación automática ni un evento
nuevo. En flujo vivo hacen falta esos puntos de integración del controlador.

Una unidad no atiende dos incidentes simultáneos. Una copia de la orden no
reinicia el reloj. Llegar no libera: `finalizar_atencion(incidente)` exige la
unidad correcta y llegada confirmada. El historial evita reabrir un servicio
terminado por una orden atrasada. La liberación de la reserva global de E5 se
coordina aparte: este crate no cambia estados privados de otros agentes.
H4/canales y H5/reasignación tolerante a fallos siguen siendo hitos posteriores.

## Comandos

Ejecutar sólo en la máquina de compilación y con el candado acordado:

```text
cargo test --locked -p agente-bomberos -- --nocapture
cargo run --locked -p agente-bomberos --example demo_rutas
cargo clippy --locked --no-deps -p agente-bomberos --all-targets -- -D warnings
```

No se modifican contratos, servicios o datos del profesor, ni se hace push.
