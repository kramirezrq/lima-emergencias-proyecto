# E4: cobertura y cruce distrital

Las pruebas de composición se ejecutan desde una copia del proyecto:

```sh
cargo test --locked -p agente-serenazgo -p agente-cobertura
cargo test --locked --manifest-path pruebas/e4-operacion/Cargo.toml
```

El segundo paquete tiene su propio workspace y Cargo.lock. Compone agentes reales sin convertir un agente en dependencia de otro. Requiere el mapa, la doctrina y el resto del árbol del curso; los include_str leen datos locales, no recursos de red. Tokio y simulador se comparan con tiempo virtual. La prueba larga exige cerrar las tareas y conservar 5.000 posiciones con bandeja de capacidad uno.

Para activar cruces hay que configurar Serenazgo con su territorio y flota, y llamar a `con_vecinos(provincia, vecinos)`; cada Vecino contiene provincia y Territorio explícitos. El mapa tiene que demostrar una frontera por arista y una ruta dentro de la unión. No se deducen límites distritales a partir de la ubicación de una zona. Debe registrarse E7 real con la misma flota. Si no se configura vecino o no hay acuerdo correspondiente, no se sale del distrito. El permiso de un incidente no amplía el puerto general PlanificadorDeRuta.

Urgencia es un supuesto operativo declarado: nivel de emergencia >=2, gravedad >=4 o heridos >0. Siempre se exige urgencia para solicitar un cruce de Serenazgo. E7 aplica además la doctrina; una aprobación de cruce no reemplaza la aprobación de despacho cuando ésta es requerida. El acuerdo es un mensaje del actor consenso dentro del bus del curso, no una credencial criptográfica.

Cobertura conserva el greedy. Para hasta quince zonas, si el presupuesto de patrullas deja un plan parcial, un rescate exacto por componentes independientes busca un plan completo que sí quepa; no inventa unidades ni afirma inviabilidad fuera de esa frontera. Las zonas pendientes se conservan explícitas si no se encuentra un plan factible. El resultado es una colocación preventiva propuesta, no una afirmación de que las unidades ya se desplazaron a esos puntos.

El aviso de una orden no ejecutable se consulta con ultimo_aviso/tomar_aviso y se emite mediante tracing. No se inventa una avería ni un plan de reemplazo. Al terminar atención fuera del distrito se conserva la posición física: este módulo no simula un regreso automático.
