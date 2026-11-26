# Cobertura preventiva — H1, H2 y H3

`Cobertura::configurada(mapa, unidades, sectores)` habilita el planificador H3.
Cada `Sector` tiene distrito y nodos autorizados explícitos. Las etiquetas de las
zonas no se extrapolan a cruces desconocidos. El constructor sin mapa
`con_unidades` conserva el diagnóstico de co-localización del H1.

## Greedy y costos

Universo: las zonas entregadas al planificador, con IDs únicos y presentes en el
mapa. Posiciones candidatas: todos los nodos de cada sector, no sólo los que
son zonas. Cada posición cubre zonas de su distrito alcanzables por calles
abiertas dentro de `tmax_s`. Una búsqueda de costos desde cada zona construye
los conjuntos; desde cada unidad se comprueba acceso a la posición.

Greedy elige el punto que cubre más zonas pendientes, desempata por nodo y
nombre de distrito, y asigna la unidad libre alcanzable más cercana, con
identificador como último desempate. Cada patrulla se usa una vez. Las rutas
son no dirigidas, de costo no negativo en segundos; no se usa distancia
geométrica para fingir tiempos de viaje. Calles cerradas o fuera de sector
no se atraviesan.

`PlanCobertura` separa patrullas/posiciones propuestas, IDs cubiertos y IDs sin
cubrir. La salida es una propuesta de ubicación: no certifica que las patrullas
ya llegaron físicamente. Si la flota o el acceso no alcanzan, el resultado es
parcial y enumera el hueco, sin inventar unidades. El tipo elegido por
`para_tipo` determina el umbral leído de doctrina.

En soluciones completas, la selección es el set cover greedy clásico. Su
cota es `(ln n + 1) * óptimo` para los mismos candidatos y conjuntos. La suite
compara con enumeración exhaustiva en 225 instancias de 1 a 15 zonas y hasta
15 posiciones; fuerza bruta y petgraph son exclusivamente de pruebas. No se
atribuye una cota de cobertura completa a planes truncados por falta de flota.

## Estado y comunicación H2

Además de IncidenteReportado y UnidadEn, el agente observa PatrullaAsignada,
UnidadAsignada, CalleCerrada y CalleReabierta, todos existentes en contratos.
Esto permite excluir reservas y recalcular caminos sin modificar el contrato.
Una patrulla ocupada o con distancia restante positiva no se reubica en el plan.
Llegar al incidente no libera la reserva. `liberar(unidad, incidente)` exige la
pareja correcta y ausencia de recorrido; una copia atrasada de la reserva no
la vuelve a ocupar. El controlador confirma el fin de servicio explícitamente.

El plan se recalcula sólo al cambiar entradas; los ticks sin cambio no repiten
salidas. Un costo/mapa inválido borra el plan anterior y emite cero cobertura,
con error tipado consultable por `ultimo_error`. Si falta el umbral no inventa
un tiempo: no publica plan y expone SinUmbral.

## Puerto y límites

`CoberturaPreventiva::cubrir` no recibe mapa. El planificador configurado lo
conserva; `PlanificadorCobertura::en_mapa` permite evaluar el mapa vigente del
Contexto sin cambiar contratos. `planificar`/`evaluar` devuelven errores tipados;
el puerto heredado, que sólo devuelve Vec, devuelve vacío ante un error.

Las fronteras de las pruebas son sintéticas. Faltan una partición territorial
real completa, H4 con canales y H5 con E7. El fin de servicio está disponible
como operación del controlador; no hay una nueva señal de red ni interfaz que
la ejecute automáticamente. No se liberan unidades por el mero paso del tiempo.

Pruebas: `cargo test --locked -p agente-cobertura`; para métricas del oráculo,
`cargo test --locked -p agente-cobertura --test cota_greedy -- --nocapture`.

## Confirmación de reservas (R2)

Con requiere_aprobacion=true, PatrullaAsignada es provisional y UnidadAsignada
es firme. Sin aprobación requerida, la salida local ya autorizada es firme. La orden válida
puede reemplazar la sugerencia de esa patrulla y libera las preselecciones
sobrantes del mismo incidente. No libera otras asignaciones firmes. Los avisos
provisionales descartados y tardíos no vuelven a bloquear unidades; una orden
autoritativa posterior sí puede confirmar una pareja antes descartada como
sugerencia. El fin de una atención sigue exigiendo confirmación explícita.

Un plan parcial de greedy **no certifica infactibilidad** con esa flota: puede
existir una combinación mejor dentro del presupuesto. La sonda independiente
con seis zonas y dos patrullas lo demuestra; con tres, greedy completa.
Ese límite de presupuesto no se corrige ni se presenta como cota violada en R2.
