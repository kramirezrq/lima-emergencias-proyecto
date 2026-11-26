# Guion de la línea base E6

Este guion describe el código H1 y sus pruebas. Actualizarlo cuando se integre H3/H5.
Los datos y prioridades son los del simulador académico.

## Predecir

Pregunta: llegan IV a t=1, II a t=2, I a t=3 y III a t=4, todos médicos con gravedad 3.
¿Cuál es el último orden y por qué no manda la gravedad igual de los cuatro?

Respuesta: I, II, III, IV, con bases 5, 4, 3, 2 y puntuaciones 1, 0.8, 0.6, 0.4.
La doctrina toma el nivel de triaje médico. E6 calcula una prioridad; no asigna ambulancias.
Comprobar con `escenarios/triaje_medico_con_clinica.json`.

## Trazar

Pregunta: en ese escenario, ¿cuántos eventos PrioridadIncidente se producen? ¿Un reporte
repetido de IV con triaje I a t=5 o UnidadEn a t=6 agrega otra publicación?

Respuesta: 1 + 2 + 3 + 4 = 10. El duplicado se ignora conservando el primer reporte,
y UnidadEn no cambia la estrategia H1. El simulador añade `t` y `origen=triaje`.
La clínica falsa anuncia cero camas a t=0; H1 no cambia prioridades por ese anuncio.
Comprobar el registro y la traza en `evidencias/` con `examples/trazar_escenario.rs`.

## Romper

Pregunta: ¿qué sucede con t=-1, nivel_emergencia=4 o prioridad base 6 en una doctrina
alterada en memoria? ¿Podemos presentar el CI verde como prueba de que H3 funciona?

Respuesta: la validación rechaza esas entradas antes de guardarlas; el mismo ID puede
entrar luego con un reporte válido. El puerto directo omite incidentes inválidos. Las
cuatro regresiones fallaban en el commit 4e81fd2 y pasan con esta corrección.
El CI no prueba H3: su criterio sigue omitido y ordenar por base no es una aproximación
con cota. La mejora ponderada tampoco prueba una mejora de la media simple.

## Modificar

Pregunta: en una prueba aislada, se cambia la prioridad base de robo de 3 a 5.
¿Qué debe cambiar y qué pasa si dos robos tienen el mismo instante?

Respuesta: el puerto devuelve puntuación 1.0 para robo usando la doctrina modificada.
En el agente, dos robos con el mismo instante quedan por ID ascendente. El puerto puro
conserva el orden recibido en empates; la cola del agente establece antes llegada e ID.
La prueba `cambio_valido_de_doctrina_se_refleja_en_el_puerto` lo verifica.
No se modifica el JSON oficial durante la ejecución ni se cambia el contrato del profesor.
