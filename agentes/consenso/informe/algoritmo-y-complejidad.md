# E7 · Informe: algoritmo y complejidad

Borrador de las secciones 2 y 3 del informe de 2 páginas (responsable: Gabriela). Notación: *n* réplicas (5 en el proyecto), *L* entradas en el log, *d* entradas en que una réplica atrasada difiere del líder.

## 2. Algoritmo

Usamos **Raft** (Ongaro y Ousterhout, 2014), implementado por nosotras, para que las 5 réplicas de la central de despacho mantengan el mismo log de eventos aunque fallen hasta 2 de ellas (con *n* = 2*f* + 1 se toleran *f* = 2 caídas).

**Estado de cada réplica.** Persistente: término actual, voto del término y log. Volátil: índice confirmado y, en el líder, `siguiente[p]` y `coincide[p]` por réplica.

**Elección de líder.** Cada réplica sortea un plazo de 150 a 300 ms. Si vence sin noticias del líder, sube el término, vota por sí misma y pide votos. Una réplica concede su voto solo si no votó en ese término y si el log del candidato está al menos tan al día como el suyo: último término mayor, o igual con índice mayor o igual. Gana quien junta la mayoría (⌊*n*/2⌋ + 1 = 3) y agrega una entrada `Nada` de su término para poder confirmar lo pendiente de términos anteriores (§8 del paper). El sorteo de plazos rompe los votos divididos; con plazos iguales el término 1 queda dividido, como lo muestra una de nuestras pruebas.

**Replicación.** El líder envía a cada réplica `Agregar(previo, término_previo, entradas, confirmado)`, que también sirve de latido cada 50 ms. Si la réplica no tiene en `previo` una entrada de ese término, rechaza, y el líder retrocede `siguiente[p]` de uno en uno hasta encontrar dónde coinciden. Al coincidir, la réplica borra lo que choca y agrega lo nuevo.

**Confirmación.** El líder confirma el índice *N* cuando la mayoría tiene `coincide ≥ N` y la entrada *N* es de su término actual (§5.4.2). Recién entonces el agente aplica el comando al estado de despacho y publica eventos (`UnidadAsignada`, `CruceAcordado`).

**Por qué es correcto.**
- *Un líder por término:* cada réplica vota una vez por término y dos mayorías de 5 siempre comparten al menos una réplica.
- *Lo confirmado no se pierde:* una entrada confirmada está en una mayoría, y la regla de «al día» impide que gane una réplica sin ella.

**Diseño del log.** Se replican hechos del despacho, no mensajes de Raft: `RegistrarIncidente`, `Asignar`, `AprobarPlan`, `MarcarAveriada`, `Reasignar`, `AcordarCruce` y `Nada`. Aplicar es idempotente: si un comando se reintenta tras caer el líder y queda dos veces en el log, no se publica dos veces.

**Dos ejecutores, una misma lógica.** La réplica (`NodoRaft`) es una máquina de estados sin hilos. La mueven:
1. El **simulador** paso a paso (10 ms por paso, con semilla), usado por el agente y por las pruebas de los criterios: misma semilla, misma ejecución.
2. **tokio** (Hito 4): cada réplica es una tarea con su buzón `mpsc`, y un enrutador hace de red y aplica caídas y particiones. Una prueba verifica que con los mismos comandos ambos ejecutores confirman lo mismo.

## 3. Complejidad

| Operación | Mensajes | Trabajo |
|---|---|---|
| Una ronda de elección | 2(*n* − 1): solicitudes y votos | O(1) por voto; O(*n*) el candidato |
| Latido del líder | *n* − 1 cada 50 ms | O(*n*) |
| Confirmar una entrada nueva (caso normal) | 2(*n* − 1), una ida y vuelta | O(*k* · *n*) por respuesta para recalcular lo confirmado, con *k* entradas aún sin confirmar (en régimen normal *k* = 1) |
| Poner al día una réplica atrasada | hasta *d* + 1 idas y vueltas (retroceso de a uno) | O(*d*) rondas; cada envío lleva hasta O(*L*) entradas |
| Aplicar una entrada al estado | — | O(log *m*), con *m* incidentes o unidades (`BTreeMap`) |
| Elegir la unidad de reemplazo | — | O(*U* · *A*): *U* unidades de la flota y *A* incidentes con asignación |
| Memoria por réplica | — | O(*L*) |

**Tiempo hasta un nuevo líder.** Tras caer el líder, las demás detectan la falta de latidos en 150 a 300 ms y una ronda de votos toma una ida y vuelta. Con voto dividido se repite con plazos nuevos; como los plazos son al azar, la probabilidad de dividir otra vez cae en cada ronda. En 200 semillas el nuevo líder siempre apareció en menos de 2 s simulados (criterio del profesor).

**Mejoras posibles (fuera del alcance).**
- Retroceder `siguiente[p]` por término y no de a uno: bajaría las rondas de O(*d*) a O(número de términos distintos).
- Mandar las entradas en lotes de tamaño fijo, en vez de todo lo pendiente.
- Compactar el log con instantáneas para que la memoria no crezca con *L*.

## Referencias

- Ongaro, D. y Ousterhout, J. (2014). *In Search of an Understandable Consensus Algorithm*. USENIX ATC.
- Código: `agentes/consenso` (Raft y agente) y `adaptadores/consenso-tokio` (Hito 4).
