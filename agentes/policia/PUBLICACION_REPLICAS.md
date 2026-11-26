# Publicaciones propias de Policía y vistas de réplica

`Policia` publica `UnidadEn` y `UnidadAveriada` conforme a su contrato existente.
`ReplicaPolicial::nueva("replica-policia-1")` registra un consumidor independiente en el
mismo ejecutor. Cada publicación propia del origen lógico `policia` se aplica a la vista
por unidad; la réplica no la reemite y no inventa calles, eventos, órdenes o movimiento.

`estado()` permite consultar posiciones/averías. `aplicar(mensaje, mapa)` permite recuperar
una vista por replay de publicaciones reales: duplicados/atrasados son no-op, una versión
conflictiva en el mismo instante se rechaza sin cambiar la vista. Posición y avería tienen
su propio tiempo; un GPS estacionario posterior no borra una avería.

La réplica valida origen lógico, tiempos finitos, nodo conocido, distancia y causa. Esto es
el modelo de identidad del bus del curso, NO autenticación criptográfica. No es Raft,
quorum, almacenamiento persistente ni entrega garantizada a otra máquina. El replay exige
un registro disponible y filtrado por el productor correspondiente.

Las pruebas usan E5 real y un aprobador simulado declarado, Policía real con avería
inyectada en su patrulla, cinco réplicas de este producto y bandejas1/64. No son cinco
Policías que sólo reciben los cierres ajenos. Infraestructura sigue siendo dueña de los
cierres; no se modifica ese contrato para completar una fila.

La prueba de control selecciona el receptor anterior `Policia::default` y mide cero llamadas
de recepción de publicaciones propias; el mismo criterio de entrega falla. La prueba
positiva usa `ReplicaPolicial`, registra las cinco recepciones y coteja las cinco vistas
contra el registro completo del productor. Sin productor no hay cambios inventados.

Integración3 y el paquete2 anterior permanecen congelados. Este sucesor requiere revisión
independiente, integración y juez; no representa prueba de pantalla ni cierra celdas ajenas.
