> Documento histórico del avance de rutas. El estado actual está en
> [INTEGRACION_AGENTE.md](INTEGRACION_AGENTE.md). La política de calles se corrigió
> conforme a E2/E3 del profesor: Bomberos está exceptuado; los ejemplos históricos
> de desvío35s y destino inaccesible por cierre ya no describen el candidato.
> La versión original se conservó como evidencia antes de esta anotación.

# E2 — Avance verificable: A* propio para Bomberos

## Alcance honesto

Esta rama añade **solo el planificador de rutas A*** en `agentes/bomberos/src/rutas.rs`.
Implementa el puerto `PlanificadorDeRuta` de `lima-contratos` y no modifica contratos
ni usa `petgraph` dentro del algoritmo. **No implementa todavía el agente completo:**
`manejar()` sigue sin procesar asignaciones, posiciones o déficit. Esa integración
requiere el trabajo del segundo integrante y conocer los nodos de unidades/incidentes.

## Qué hace cada estructura

1. `vecinos` contiene las aristas abiertas de cada nodo, con costo en segundos.
2. `mejores[n]` guarda `g(n)`: el menor costo descubierto desde el origen.
3. `anterior[n]` guarda el predecesor elegido para reconstruir la ruta.
4. `BinaryHeap<Candidato>` extrae el menor `f(n)=g(n)+h(n)` gracias al orden invertido.
5. Cuando se descubre una ruta mejor, se guarda el nuevo `g`, cambia el predecesor
   y se introduce un nuevo candidato. Una entrada antigua se ignora al extraerla.
6. Al extraer el destino, reconstruimos el camino hacia atrás con `anterior`.

## Heurística (admisible y consistente si el mapa es válido)

Sea `d_geo(x, y)` la distancia Haversine en metros. Para cada calle **abierta**:

`lambda = min(costo_s(calle) / d_geo(extremos))` cuando `d_geo > 0`.

La heurística es `h(n) = lambda * d_geo(n, destino)` en segundos.

Con pesos no negativos, distancias geográficas métricas y `lambda` calculado
sobre todas las calles utilizables: cada calle cuesta al menos `lambda`
por su separación geográfica. Por la desigualdad triangular, ninguna ruta
puede costar menos que `h(n)`. Además la heurística satisface
`h(u) <= peso(u,v) + h(v)` (consistencia).

Si no se puede calcular un factor seguro, se usa `lambda = 0`, reduciéndose
a la variante Dijkstra (correcta, pero sin guía geográfica).

## Validación / comandos (deben ejecutarse en un equipo con Rust)

Desde la raíz del repositorio:

```powershell
cargo fmt -p agente-bomberos
cargo test -p agente-bomberos
cargo test -p agente-bomberos cien_pares_contra_petgraph_en_mapa_real -- --nocapture
cargo run -p agente-bomberos --example demo_rutas
cargo fmt -p agente-bomberos -- --check
```

Resultados **esperados** de la demo (no deben anunciarse como observados sin ejecutar):

- Calles abiertas: `0 → 1 → 3`, `20 s`.
- Calle 1–3 cerrada: `0 → 2 → 3`, `35 s`.
- Ambos accesos al nodo 3 cerrados: `None`.
- El test de 100 pares contrasta el costo con `lima-adaptadores-grafo` usando un generador
  determinista de nodos y valida los pasos de las rutas.

## Pendientes, sin disfrazarlos de funcionalidades terminadas

- Integrar `manejar()` y los estados de unidades con E5 y el simulador.
- Resolver cómo obtener origen y destino a partir de los eventos actuales,
  que por sí solos no aportan las ubicaciones.
- Probar averías, demandas y déficit una sola vez por incidente.
- Validar qué política rige los cierres para vehículos de emergencia.
- Pegar una **captura real** de Cargo, no una salida esperada.

**Recomendación para exposición:** enseñar el código, ejecutar la demo y las pruebas,
explicar el alcance acotado y mostrar los siguientes pasos de integración.
