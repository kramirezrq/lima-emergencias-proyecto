# Estado final de la entrega — 22 de noviembre de 2026

Código funcional comprobado: **`cf007c29743ab3343c7c050a1ce6d89cfd3f0798`**,
con Policía H5 y Admisión R4 integradas. La revisión documental posterior no
modifica código, dependencias, contratos, catálogo, escenarios ni binarios.
Los documentos de integraciones anteriores son cortes históricos.

## Estado de 48 casillas

**45 C, 0 parciales, 3 F.** C significa acreditada en el alcance escrito;
no son 45 entregas finales ni un porcentaje de proyecto terminado.

|Agente|H1|H2|H3|H4|H5|
|---|---|---|---|---|---|
|E1 Ambulancia|C|C|—|C|C|
|E2 Bomberos|C|C|—|C|C|
|E3 Policía|C|C|—|C|C|
|E3 Infraestructura|C|C|—|C|C|
|E4 Serenazgo|C|—|C|C|C|
|E4 Cobertura|—|—|C|C|—|
|E5 Despachador|C|C|C|—|F|
|E6 Triaje|C|—|C†|C|C|
|E7 Consenso|C|—|—|C|C|
|E8 Admisión|C|C|C*|—|—|
|E8 Comandante / Águila|—|—|—|F|F|
|E9 Clínicas|C|C|C|C|C|
|E10 Enlace de campo|C|C|C|C|C|

— no es una casilla aplicable. Las tres F son comprobaciones humanas pendientes:

1. **E5 H5:** falta acreditar la aprobación/rechazo humano por uso real.
2. **Comandante/Águila H4:** falta completar el recorrido nativo de interfaz/mapa.
3. **Comandante/Águila H5:** falta acreditar decisiones, cierre y reapertura nativos.

### †Triaje H3: C con reserva de modelo, no cambio de métrica

El criterio escrito exige media de respuesta menor que FIFO en ocho de diez
escenarios con semillas distintas y no fija duración de las atenciones. La
aclaración recibida del profesor exige **promedio simple, no ponderado**.
El banco heterogéneo ya declarado satisface nueve de diez por sus columnas
`fifo_respuesta` y `e6_respuesta`: cuarenta casos completos por política, un
recurso, costos heterogéneos estimados de10–500s y semillas1–10, sin cambiarlos
ahora. La semilla4 se conserva perdedora: **5700,1s frente a5648,3s de FIFO**.
No son tiempos de viaje físicos ni un resultado universal de prioridad clínica.

Reserva textual:

> con el ejemplo uniforme del repositorio (todas las atenciones de 60 s) el promedio simple empata con FIFO en las 10 semillas, por la demostración adjunta

Se adjuntan los [diez resultados heterogéneos originales](evidencias/TRIAJE_FIFO_HETEROGENEO.csv),
el [control uniforme original](evidencias/TRIAJE_FIFO_UNIFORME.csv) y la
[demostración uniforme íntegra](TRIAJE_MODELO_UNIFORME.md). La demostración conserva
su conclusión condicional de F para aquel requisito uniforme; no se la convierte
en un test verde ni se borra el diagnóstico previo. La C actual sólo acredita el
banco heterogéneo bajo el criterio general, con esta reserva. No se usaron las
columnas ponderadas para contar victorias, ni se ocultó la semilla4.

## Reservas de las casillas acreditadas

- **Admisión H3 (C* funcional con reservas):** se usó Qwen local, **no Muse Spark
  ni Glimmer**. El catálogo confirma una dirección y cinco alias, no todo Surco.
  Dos nominales conocidos producen `IncidenteReportado`; S20 y K03 se descartan
  por abstención antes del borrador; una cuadra dudosa pide repetir. Los veinte
  textos originales conservan **cero incidentes, un descarte y diecinueve
  peticiones de repetir**. No se presenta como cobertura 20/20 ni como satisfacción
  del requisito literal del modelo Muse. La API nueva es explícita; los consumidores
  genéricos anteriores no se migran solos.
- ASR: 38/437 = **8,70 % agregado**, veinte audios sintéticos y pesos Whisper
  oficiales locales, no Groq. Diecinueve de veinte clips están bajo 15 %;
  S14 queda en 18,18 %. No acredita voces humanas ni ruido real.
- Policía H5: publicación propia probada con cinco réplicas y productor real;
  no acredita red física, Raft, disco durable ni autenticación criptográfica.
- Bomberos: en tick20 permanece un GPS ya en vuelo; la igualdad exacta Sim/Tokio
  se verifica fuera de esa frontera en20.5. No se filtra ese mensaje. La detención
  tras recibir la invalidación sí está probada.
- Cobertura/rescate: alcance de hasta quince zonas/componentes independientes.
  El despachador aún no comprueba factibilidad de la ruta ante un cierre.
- Hubo calentamiento técnico del modelo, no una sonda previa específica de formato;
  no se acredita retroactivamente una comprobación anterior que no se ejecutó.

## Qué se comprobó y cómo repetir lo ordinario

En Linux arm64 se ejecutaron **518 pruebas Rust, cero fallos y cero ignoradas**;
Admisión all-targets dio64. UI dio64 y typecheck/build verde. Los bancos adicionales,
los puertos reales y el replay HTTP guardado no se suman como pruebas sin solapamiento.
No se vuelven a llamar modelos o ASR por ejecutar la suite ordinaria.

Desde la raíz del repositorio:

```sh
cargo test --workspace
```

El shell Tauri queda excluido del workspace por el manifiesto. Esta comprobación
no instala ni abre Águila ni acredita clics en Windows. El clippy del alcance
modificado pasó, pero **clippy global conserva un rojo de código provisto** en
`falsos/src/priorizadores.rs` (`unnecessary_sort_by`); no se oculta ni se declara verde.

## Binario e historia conservados

El Águila Windows ya entregado proviene de **`5ebddda`**, no de la fuente posterior
con R4. Su guía R3 fue aceptada por lectura; faltan los clics nativos. Esta revisión
no recompila ni sustituye ese ejecutable.

`lima-emergencias-main.zip` es una referencia heredada de Git LFS: el árbol Git
contiene un puntero de134bytes a un objeto de231.544.674bytes con compilados antiguos.
El puntero no es un ZIP utilizable. Un bundle Git no transporta por sí mismo ese
contenido LFS. El historial también conserva rutas académicas personales de una
versión retirada de A*: no se reescribe ni se anonimiza autoría ajena en esta entrega.
Antes de distribuir la herencia completa corresponde decidir con sus autores y
el profesor. No se declara el historial depurado por haber corregido la punta.

La entrega de fuente, el uso nativo de Windows y la revisión final de seguridad
son comprobaciones distintas. Este documento no convierte lo pendiente en aprobado.
