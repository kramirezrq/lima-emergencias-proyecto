# Doctrina de emergencias: el Estado respalda roles, no números

**Fecha:** 2026-11-03 · **Alcance:** contraste del diseño multiagente de Lima (Proyecto Lima, ESAN, ADA 2026-2) con normas y documentos oficiales peruanos. Solo datos simulados.

**Leyenda de evidencia:** **[O]** texto oficial leído; **[O*]** oficial, leído solo vía resumen de herramienta (verificar numeración de artículos); **[P]** prensa o agregador; **[I]** inferencia de los investigadores.

## Resumen

1. Los **roles** del diseño tienen respaldo oficial: PNP, bomberos y salud son entidades de primera respuesta ([DS 048-2011-PCM](https://www.congreso.gob.pe/Docs/DGP/DIDP/files/ds_048-2011-pcm.pdf), art. 46.2); el SAMU opera con médico regulador; el serenazgo apoya a la PNP.
2. Los **números** de `doctrina.json` (prioridad_base, demanda por tipo, tiempos máximos, reserva mínima, tope de 5 unidades) **no tienen respaldo oficial**: no se halló ninguna meta de tiempo en minutos ni protocolo público de despacho por tipo. Deben rotularse "supuesto de diseño, sin norma pública".
3. Hay **dos contradicciones concretas** (la del cruce de distrito quedó resuelta, ver abajo): (b) "riña = 1 serenazgo" omite que el serenazgo notifica y apoya a la PNP y no porta armas; (c) `max_unidades_por_incidente: 5` y "incendio = 3 bomberos" quedan muy por debajo de incendios reales (16 unidades en código 3 en Surco [P]; ~70 en código 4 en Barrios Altos [O]).
4. La **aprobación humana** está respaldada: DS 115-2025-PCM art. 28.11 [O*] y la autoridad local humana del SINAGERD. Falta añadir la capacidad de detener o invalidar un plan ya aprobado. El Sistema de Comando de Incidentes (SCI) no se pudo verificar en norma peruana; por decisión de diseño no hace falta (ver abajo).
5. **Corrección del brief:** la "Ley 29611" no resultó ser la ley de serenazgo. La norma específica es la **Ley 31297** (Servicio de Serenazgo Municipal), junto con la Ley 27933 (SINASEC) y su reglamento modificado por DS 001-2025-IN.
6. **Decisiones de diseño (3-nov-2026):** (i) el cruce de distrito del serenazgo **se permite** porque son urgencias y la Ley 31297 (art. 14) lo autoriza dentro de la misma provincia; (ii) el "Comandante" **no necesita norma del SCI**: al ser un sistema con IA, es el supervisor humano que exige el DS 115-2025-PCM (art. 28.11 [O*]). Ambas quedan reflejadas en el documento del proyecto.
7. El **911** está en marcha blanca (Lima y Callao) desde enero 2026 y no integra al serenazgo; no debe presentarse como servicio operativo.

## Tabla de contraste: diseño → veredicto → fuente → ajuste

| # | Diseño | Veredicto | Fuente (tipo) | Ajuste sugerido |
|---|---|---|---|---|
| 1 | Tipos: incendio, accidente, médico, robo, riña | **Confirmado parcial** (incendio, accidente, médico). Robo y riña **sin respaldo** como catálogo. | CGBVP reportó urgencias médicas, fugas de gas, incendios, accidentes vehiculares, rescates y cortocircuitos ([Perú21](https://peru21.pe/lima/jose-vega-antonio-cuerpo-general-de-bomberos-voluntarios-rechaza-afirmaciones-de-vocero-de-upp-en-el-congreso-nndc-noticia/)) [P]. Áreas CGBVP: incendios, accidentes, rescates, sustancias peligrosas ([gob.pe](https://www.gob.pe/cuerpo-general-de-bomberos-voluntarios-del-peru)) [O]. | Agregar `fuga_gas` y `rescate`. No existe catálogo oficial único de tipos. |
| 2 | prioridad_base 5/4/4/3/2 | **Sin respaldo oficial**. Solo el triaje médico tiene escala oficial I–IV. | NTS 042 (RM 386-2006/MINSA), citada en [guía hospitalaria](https://cdn.www.gob.pe/uploads/document/file/6958033/6002262-atencion-de-urgencias-y-emergencias-adulto.pdf) [O] | Rotular como supuesto. Mapear I–IV a la escala 1–5 para `medico` (ver sección 4). |
| 3 | Incendio = 3 bomberos + 1 ambulancia + 1 policía | **Sin respaldo**; orden de magnitud **contradicho** para incendios mayores. | Código 1 = 1–2 unidades ([Correo](https://diariocorreo.pe/peru/codigos-de-incendio-en-peru-que-significan-y-como-se-clasifican-noticia/)) [P]. Surco 26-mar-2026, código 3: ≥16 unidades, 1 ambulancia SAMU ([Gestión](https://gestion.pe/peru/incendio-en-surco-16-unidades-de-bomberos-atienden-siniestro-en-fabrica-textil-noticia/)) [P]. Barrios Altos, código 4: ~70 unidades ([Congreso](https://www.congreso.gob.pe/Docs/comisiones2024/Fiscalizacion/files/sesiones_ordinarias/ppt_bomberos.pdf)) [O]. | Parametrizar demanda por código de incendio (1–5). El diseño actual equivale a "código 1–2". Marcar los anclajes como dos casos, no una regla. |
| 4 | Accidente = ambulancia + policía + bomberos | **Confirmado (roles)**; cantidades sin respaldo. | Ley 31297 art. 5: el sereno informa a la PNP, coordina con bomberos y apoya el tránsito solo subsidiariamente ([Ley 31297](https://leyes.congreso.gob.pe/Documentos/2016_2021/ADLP/Texto_Consolidado/31297-TXM.pdf)) [O]. Liderazgo de la PNP en accidentes: [I]. | Añadir serenazgo opcional (aseguramiento y desvío) sin ocupar la plaza de la PNP. |
| 5 | Médico = 1 ambulancia | **Confirmado (rol)**. El diseño no distingue tipo de ambulancia. | SAMU/106: el médico regulador decide el envío según gravedad ([Andina](https://andina.pe/agencia/noticia-en-caso-emergencia-como-opera-servicio-gratuito-del-samu-el-peru-1040231.aspx)) [P]. Ambulancias I, II y III según NTS 051 (RM 953-2006/MINSA), leída de forma secundaria ([Predictamen](https://www.congreso.gob.pe/Docs/comisiones2022/Salud/files/dictamenes/predictamen_1734_y_2913_samu.pdf)) [O]. | Agregar `tipo_ambulancia` (I–III) según prioridad y un paso de "regulación médica". |
| 6 | Robo = 1 policía | **Confirmado**. La PNP actúa de oficio en emergencias. | DS 048-2011-PCM art. 15.3 [O]; Ley 31297 art. 5 y 7: el serenazgo notifica y apoya a la PNP en flagrancia [O]. | Sin cambio. Opcional: serenazgo como apoyo de contención. |
| 7 | Riña = 1 serenazgo | **Contradicho parcialmente**. El serenazgo contiene y notifica, y no porta armas de fuego. | Ley 31297 art. 9 d), 5 d) y 7 e) [O]. Que la PNP asuma si hay delito: [I]. | Riña = serenazgo + evento "NotificarPNP"; escalar a policía si hay delito o flagrancia. |
| 8 | tiempo_max_s: 480/420/480/600/600 | **Sin respaldo oficial**. | DL 1590 art. 10.1 solo exige "la mayor celeridad posible" ([DL 1590](https://cdn.www.gob.pe/uploads/document/file/5535939/4924985-d-leg-1590.pdf)) [O*]. Promedios reportados: CGBVP 12 min, 2020, autoinformado [P]; SAMU Lima 12 min, bajó de 14 ([El Peruano](https://elperuano.pe/noticia/283695-entre-urgencias-y-emergencias-samu-cumple-hoy-14-anos-salvando-vidas)) [P]. | Rotular "meta de diseño". Los topes de 7–8 min son más exigentes que los promedios reales: úselos como meta, no como línea base. Definir el tiempo como "confirmación de llamada → llegada de la primera unidad", como el indicador 1973 del MEF ([MEF](https://www.mef.gob.pe/contenidos/presu_publ/ppr/estr_program/PP_0048_RESULTADO_2024.pdf)) [O]. |
| 9 | max_unidades_por_incidente = 5 | **Sin respaldo; contradicho** para incendios mayores (casos 16 y ~70 unidades, ver fila 3). | Ídem fila 3. | Tope por tipo; para incendios, función del código. |
| 10 | permitir_cruce_distrito = true | **Confirmado con condición** (resuelto 3-nov-2026): el cruce se permite solo por urgencia y dentro de la misma provincia; sin restricción hallada para PNP, CGBVP y SAMU. | Ley 31297 art. 9 b): el sereno no sale de su jurisdicción salvo lo que permita el reglamento; art. 14: otros distritos de la misma provincia por urgencia, formalizable con convenio [O]. Apoyo de bomberos de otros distritos en código 4: [P]. | Mantener `permitir_cruce_distrito: true`; para el serenazgo, condicionarlo a `urgencia` y misma provincia, con acuerdo de E7 registrado en el log. |
| 11 | requiere_aprobacion = true (Comandante humano) | **Confirmado**. | DS 115-2025-PCM art. 28.11: supervisión humana con capacidad de detener, corregir o invalidar [O*]. Clasificación como alto riesgo (art. 24.1.i): [I]. En el SINAGERD decide el alcalde o coordinador del COEL ([DS 048-2011-PCM](https://www.congreso.gob.pe/Docs/DGP/DIDP/files/ds_048-2011-pcm.pdf), art. 17 y 51) [O]. | Añadir evento `PlanInvalidado` (anulación posterior a la aprobación) y registro de auditoría. |
| 12 | reserva_minima ambulancia = 1 | **Sin respaldo oficial**. | Ninguna norma hallada. | Supuesto de diseño. Justificable por la escasez de flota SAMU (cifras en vacíos). |
| 13 | E1 Ambulancia (A*, destino lo indica E9) | **Parcial**. El destino lo coordina el médico regulador de la Central 106. | Andina [P]; Ley 27604 [O] (ver fila 21). | E9 propone destino; el regulador (humano o simulado) lo confirma. |
| 14 | E2 Bomberos multi-unidad con déficit | **Confirmado (realismo)**. | Flota nacional: 1,618 vehículos, 498 inoperativos (~31%) a marzo 2025 ([Congreso](https://www.congreso.gob.pe/Docs/comisiones2024/Fiscalizacion/files/sesiones_ordinarias/ppt_bomberos.pdf)) [O]. Contraloría, Lima: 431 unidades sin revisión técnica ([Gestión](https://gestion.pe/peru/contraloria-mas-de-s-36-mlls-no-ejecutados-para-compra-y-mantenimiento-de-vehiculos-de-bomberos-noticia/)) [P]. | Modelar indisponibilidad base (~30%) y falta de agua en hidrantes como factor. Mutuo auxilio: sin norma verificada. |
| 15 | E3 Policía + Infraestructura (cierres/reaperturas) | **Parcial / contradicho en atribución**: no hay emisor único de cierres. | MML emite por resolución de subgerencia; PNP monitorea; exceptúa ambulancias y bomberos ([Caretas](https://caretas.pe/sociedad/municipalidad-de-lima-cerrara-calles-y-avenidas-este-sabado-27-de-junio-por-convocatoria-de-marchas-revisa-el-mapa-de-desvios/)) [P]. Competencias MML/ATU/MTC/distritos: no verificadas. | `CalleCerrada` con campos `emisor`, `latencia` y `confiabilidad`. El sistema propone cierres y rutas alternas; la autoridad vial decide [I]. |
| 16 | E4 Serenazgo + cobertura (set cover greedy) | **Confirmado (concepto)**. | Ley 31297 arts. 13–16: sectores de patrullaje comunes con la PNP, bajo liderazgo operativo del comisario [O]. Surco: 1,600 serenos vs 485 policías ([Municipalidad de Surco](https://www.congreso.gob.pe/Docs/comisiones2024/DefensaNacional/files/presentaciones/presentacion-mdss-17-03-2025/so-11-exposicion-muni-santiago-de-surco.pdf)) [O, autodeclarado]. | Sectores compartidos PNP–serenazgo. Capacidad de E4 mayor que la de E3 en Surco. |
| 17 | E5 Despachador (flujo máximo + doctrina) | **Compatible**; no hay norma sobre algoritmo. | La Central 911 centraliza el despacho en la plataforma SAGE ([Andina](https://andina.pe/agencia/noticia-central-911-atiende-exito-sus-primeras-llamadas-reales-durante-fase-pruebas-1076189.aspx)) [P]; su diseño interno no es público. | Presentarlo como "análogo a SAGE (inferencia)". |
| 18 | E6 Triaje (prioridad 0–1, cola) | **Parcial**. NTS 042 rige el triaje hospitalario de emergencia, no el despacho prehospitalario. | NTS 042: prioridades I–IV [O]; tiempos por prioridad **no verificados** (solo "<10 min" para II en una hoja hospitalaria). | Salida discreta I–IV + puntaje continuo; umbrales en minutos como supuesto. |
| 19 | E7 Consenso (Raft, reasignación) | **Neutral**: es decisión técnica, no regulada. La fragilidad de flota la respalda (fila 14). | Escalamiento distrital → provincial → regional → INDECI (PNOE, [FAOLEX](https://faolex.fao.org/docs/pdf/per76626.pdf)) [O, OCR deteriorado]. | Justificar Raft por tolerancia a fallos, no por norma. |
| 20 | E8 Admisión (voz → texto → JSON) + Comandante | **Admisión confirmada**; **"Comandante" resuelto por diseño**: es la supervisión humana del sistema de IA (DS 115-2025-PCM art. 28.11), no un cargo del SCI. | Flujo 911: llamada, filtro de llamadas malintencionadas, clasificación/registro, derivación ([Pronatel](https://www.pronatel.gob.pe/central911/informacion_911_20022023.pdf)) [O]. SAMU pide datos del paciente, ubicación y síntomas [P]. SCI no verificado. | Añadir filtro de llamadas falsas y geolocalización. Mantener "Comandante" como rol de diseño (supervisor humano de la IA). |
| 21 | E9 Clínicas (camas con reserva atómica) | **Parcial**. Obligación de atender confirmada; sistema oficial de camas **no verificado**. | Ley 27604: toda IPRESS debe atender emergencias con riesgo vital, sin excepción ([Ley 27604](https://www.congreso.gob.pe/Docs/congresistas2001/ElviradelaPuente/files/leyes/ley-27604.pdf)) [O]. Referencia y contrarreferencia: NTS 018 (RM 751-2004/MINSA) [O, secundaria]. | Ninguna clínica rechaza por pago ante riesgo vital. La reserva atómica es mecanismo de simulación, no práctica oficial. |
| 22 | Eventos (IncidenteReportado … CamasDisponibles) | **Compatible**; sin norma. | El COEN usa Reporte Preliminar, Complementario e Informe de Emergencia ([MAPRO COEN](https://cdn.www.gob.pe/uploads/document/file/3470616/005%20MAPRO%20VISADO%20COEN.pdf.pdf)) [O]. | Agregar `nivel_emergencia` y evento `NotificarPNP`. |

## Supuestos que deben rotularse "supuesto de diseño, sin norma pública"

| Parámetro | Por qué es supuesto |
|---|---|
| `prioridad_base` 5/4/4/3/2 | Ninguna norma ordena incendio, accidente, robo y riña entre sí. |
| Demanda por tipo (3+1+1, 1+1+1, 1, 1, 1) | No hay protocolo público de unidades por tipo; solo dos casos de prensa o documentos de código 3 y 4. |
| `tiempo_max_respuesta_s` (480/420/480/600/600) | Ningún estándar peruano en minutos; DL 1590 solo dice "mayor celeridad posible". |
| `max_unidades_por_incidente` = 5 | Sin norma; casos reales superan 16 unidades en incendios. |
| `reserva_minima` ambulancia = 1 | Sin norma. |
| Prioridad 0–1 de E6 y umbrales de cola | Los tiempos por prioridad de la NTS 042 no se pudieron leer. |
| Indisponibilidad de flota (~30%) | Cifra nacional de CGBVP a marzo 2025; no es dato de Lima. |
| Rol de "Comandante" | Resuelto: rol de diseño con base en el DS 115-2025-PCM art. 28.11; no requiere norma del SCI. |

## Vacíos no verificados y documento a conseguir

| Vacío | Documento a solicitar o conseguir |
|---|---|
| Clasificación de COE distritales, quién dirige y plazos de reporte | Anexo de **RM 258-2021-PCM** (solo se leyó el preámbulo y arts. 1–3) |
| Protocolos de actuación en niveles 4 y 5 | Anexos de **RJ 143-2023-INDECI/JEF**; no menciona SCI en el texto leído |
| SCI como norma peruana (ya no bloquea el diseño) | Norma INDECI/CGBVP sobre SCI; la RJ 176-2022-INDECI apareció sin ser leída; la RJ 266-2023 no trata el SCI |
| Despacho SAMU, categorización de llamadas, tiempos, ficha prehospitalaria | **Manual de Operaciones del SAMU** (RM de 2011; el número 944-2011 sale del nombre del archivo, no confirmado) |
| Tiempos máximos del triaje (I–IV) | PDF de **RM 386-2006/MINSA** (NTS 042); la copia en gob.pe no se pudo leer. Verificar también si la RM 894-2025-MINSA tiene relación |
| Reglamento del DL 1590 y protocolos de derivación del 911 | Decreto supremo del reglamento (plazo legal de 120 días hábiles desde dic-2023; no se halló) |
| Sistema oficial de reporte de camas | Normativa SUSALUD, RENIPRESS o COE Salud |
| Protocolo oficial de despacho de bomberos por código y mutuo auxilio | Documentos del CGBVP/INBP (texto de DL 1260 art. 5 y DL 1593 no leídos) |
| Excepciones para que el serenazgo salga de su distrito | Reglamento de la Ley 31297 (no hallado) |
| Competencias viales (MML, ATU, MTC, distritos, PNP) y vigencia de la Ordenanza MML 1680 | Ley 27972, Ley 30900, Ordenanza MML 2817 (declara emergencia el tránsito; contenido no leído) |
| Tipologías y prioridades de la 105 y del 911 | Documentación Mininter/Pronatel (el fetch de mininter.gob.pe fue bloqueado) |
| Estadísticas oficiales recientes por tipo y distrito; tiempos de respuesta | Datos CGBVP, SAMU e INEI 2021–2025 (solo hay una serie de ene–jul 2020 por prensa) |
| Texto operativo del PLANAGERD 2022-2030 (DS 115-2022-PCM) | Documento en gob.pe (falló la descarga) |
| Calificación como "alto riesgo" y exclusión del art. 4.b | Consulta a la SGTD-PCM; texto del DS 115-2025-PCM contra El Peruano |
| Vigencia de Directiva 001-2009-DIRGEN-PNP (policía a bordo de móvil municipal) | Verificar con Mininter; la Ley 31297 no la repite en lo extraído |

## Cambios concretos propuestos

### `doctrina.json`

```json
{
  "incidentes": {
    "incendio":   {"prioridad_base": 5, "supuesto": true, "codigo_incendio": "1-5 (referencia prensa)"},
    "fuga_gas":   {"prioridad_base": 4, "supuesto": true, "nota": "categoria reportada por CGBVP"},
    "rescate":    {"prioridad_base": 4, "supuesto": true},
    "medico":     {"prioridad_base": "mapa NTS042 I-IV -> 5/4/3/2", "supuesto": true},
    "robo":       {"prioridad_base": 3, "supuesto": true},
    "rina":       {"prioridad_base": 2, "supuesto": true, "demanda": "1 serenazgo + notificar PNP"}
  },
  "reglas": {
    "permitir_cruce_distrito": {"serenazgo": "solo_urgencia_misma_provincia", "pnp": true, "bomberos": true, "samu": true},
    "requiere_aprobacion": true,
    "permitir_invalidar_plan_aprobado": true,
    "nivel_emergencia_max_simulado": 3
  }
}
```

Los valores de `prioridad_base` para `fuga_gas` y `rescate` son propuestas del equipo, no norma. Ninguna cifra de este bloque tiene fuente oficial.

### Fichas E1–E9

| Ficha | Cambio |
|---|---|
| E1 | `tipo_ambulancia` I–III; el destino lo propone E9 y lo confirma el médico regulador. |
| E2 | Demanda por código de incendio 1–5; indisponibilidad base ~30%; factor "hidrantes sin agua". |
| E3 | `CalleCerrada` con `emisor`, `latencia`, `confiabilidad`; excepción para ambulancias y bomberos; el sistema propone y la autoridad vial decide. |
| E4 | Serenazgo no porta armas, apoya y notifica a la PNP; cruce de distrito solo por urgencia y dentro de la misma provincia (art. 14), acordado con E7; sectores compartidos con la PNP. |
| E5 | Plan propuesto con rótulo "meta de diseño"; sin fingir equivalencia con SAGE. |
| E6 | Mapear NTS 042: I → 5, II → 4, III → 3, IV → 2 (**mapeo propuesto por el equipo**, no oficial); umbrales en minutos como supuesto. |
| E7 | Justificar Raft por fallos de flota; no por norma. |
| E8 | Filtro de llamadas falsas; geolocalización; campos mínimos: ubicación, síntomas, tipo, fecha-hora. "Comandante" se declara rol de diseño (supervisor humano de la IA); añadir `PlanInvalidado`. |
| E9 | Ninguna clínica rechaza por pago ante riesgo vital; categorías de establecimiento I–III (conocimiento general, no verificado) no se mapean a UCI/EMERG/GEN sin fuente. |

### Escalas que no deben confundirse

| Escala | Qué es | Fuente |
|---|---|---|
| Nivel de emergencia 1–5 | Magnitud: 1–3 gestión local o regional; 4 requiere Estado de Emergencia; 5 gran magnitud | DS 048-2011-PCM art. 43.2 [O] |
| Código de incendio 1–5 | Despliegue de bomberos | Correo y Gestión [P] |
| Alerta I–IV (verde a roja) | POE Surco 2018-2021, vencido | [POE Surco](https://www.munisurco.gob.pe//wp-content/uploads/2022/09/Plan%20de%20Operaciones%20de%20Emergencia%202018%20-%202021.pdf) [O] |
| `prioridad_base` 1–5 | Escala del diseño, sin norma | Diseño |

Los incidentes urbanos típicos son nivel 1–3 [I]. Añadir `nivel_emergencia` al incidente evita confundir las cuatro escalas.

## Fuentes

**Normas y documentos oficiales**
- DS 048-2011-PCM, Reglamento de la Ley 29664 (SINAGERD): https://www.congreso.gob.pe/Docs/DGP/DIDP/files/ds_048-2011-pcm.pdf
- DS 115-2022-PCM, PLANAGERD 2022-2030 (solo fecha y número): https://busquedas.elperuano.pe/dispositivo/NL/2104793-1
- RM 258-2021-PCM, Lineamientos COE (solo preámbulo): https://busquedas.elperuano.pe/dispositivo/NL/2008076-1
- RM 136-2020-PCM, POE; RM 171-2018-PCM, EDAN (solo citada de segunda mano)
- Manual de Procedimientos del COEN (MAPRO): https://cdn.www.gob.pe/uploads/document/file/3470616/005%20MAPRO%20VISADO%20COEN.pdf.pdf
- RJ 143-2023-INDECI/JEF: https://cdn.www.gob.pe/uploads/document/file/4666731/RESOLUCION%20JEFATURAL-000143-2023-JEF%20INDECI.pdf
- PNOE, DS 098-2007-PCM: https://faolex.fao.org/docs/pdf/per76626.pdf
- POE Santiago de Surco 2018-2021: https://www.munisurco.gob.pe//wp-content/uploads/2022/09/Plan%20de%20Operaciones%20de%20Emergencia%202018%20-%202021.pdf
- DL 1590, Central 911: https://cdn.www.gob.pe/uploads/document/file/5535939/4924985-d-leg-1590.pdf
- Pronatel, Central 911 (feb 2023): https://www.pronatel.gob.pe/central911/informacion_911_20022023.pdf
- DS 115-2025-PCM, Reglamento de la Ley 31814: https://www.congreso.gob.pe/Docs/DGP/DIDP/files/ds_115-2025-pcm.pdf
- Ley 31297, Servicio de Serenazgo Municipal (texto consolidado): https://leyes.congreso.gob.pe/Documentos/2016_2021/ADLP/Texto_Consolidado/31297-TXM.pdf
- DS 001-2025-IN (modifica DS 011-2014-IN, Reglamento de la Ley 27933): https://busquedas.elperuano.pe/dispositivo/NL/2370824-2
- Directiva 001-2009-DIRGEN-PNP/EMG (patrullaje integrado): https://www.muniate.gob.pe/areas/SGSC/img/codisec/normas/lineamientos-para-el-patrullaje-integrado-PNP-y-Muni.pdf
- Contraloría, Informe 30570-2021-CG/DSNC-ADE: https://apps8.contraloria.gob.pe/SPIC/srvDownload/ViewPDF?CRES_CODIGO=2022CPOL17100009&TIPOARCHIVO=ADJUNTO
- Ley 31417 (modifica DL 1260): https://busquedas.elperuano.pe/dispositivo/NL/2039240-1
- CGBVP en gob.pe: https://www.gob.pe/cuerpo-general-de-bomberos-voluntarios-del-peru
- Congreso, Comisión de Fiscalización, presentación de bomberos (2025): https://www.congreso.gob.pe/Docs/comisiones2024/Fiscalizacion/files/sesiones_ordinarias/ppt_bomberos.pdf
- MEF, PP 0048 (resultado 2024 y producto 2026): https://www.mef.gob.pe/contenidos/presu_publ/ppr/estr_program/PP_0048_RESULTADO_2024.pdf
- Municipalidad de Surco, exposición al Congreso (17-mar-2025): https://www.congreso.gob.pe/Docs/comisiones2024/DefensaNacional/files/presentaciones/presentacion-mdss-17-03-2025/so-11-exposicion-muni-santiago-de-surco.pdf
- NTS 042-MINSA/DGSP-V.01 (RM 386-2006/MINSA), vía guía hospitalaria: https://cdn.www.gob.pe/uploads/document/file/6958033/6002262-atencion-de-urgencias-y-emergencias-adulto.pdf
- Predictamen proyectos 1734 y 2913 (SAMU; NTS 051, RM 953-2006/MINSA): https://www.congreso.gob.pe/Docs/comisiones2022/Salud/files/dictamenes/predictamen_1734_y_2913_samu.pdf
- Ley 27604: https://www.congreso.gob.pe/Docs/congresistas2001/ElviradelaPuente/files/leyes/ley-27604.pdf
- RM 434-2021/MINSA, Directiva 306-MINSA/2021/DIGTEL: https://busquedas.elperuano.pe/dispositivo/NL/1938961-2
- NTS 018-MINSA/DGSP-V.01 (RM 751-2004/MINSA), vía RDE de clasificación de ambulancia: https://cdn.www.gob.pe/uploads/document/file/6109573/5401928-rde-026-clasificar-ambulancia-urbana-tipo-ii-de-ipress-incamay-salud-chiclayo.pdf

**Prensa y secundarias (no oficiales)**
- Correo, códigos de incendio: https://diariocorreo.pe/peru/codigos-de-incendio-en-peru-que-significan-y-como-se-clasifican-noticia/
- Gestión, incendio en Surco (26-mar-2026): https://gestion.pe/peru/incendio-en-surco-16-unidades-de-bomberos-atienden-siniestro-en-fabrica-textil-noticia/
- Gestión, Contraloría y flota de bomberos: https://gestion.pe/peru/contraloria-mas-de-s-36-mlls-no-ejecutados-para-compra-y-mantenimiento-de-vehiculos-de-bomberos-noticia/
- Perú21, estadísticas CGBVP 2020 y 12 minutos: https://peru21.pe/lima/jose-vega-antonio-cuerpo-general-de-bomberos-voluntarios-rechaza-afirmaciones-de-vocero-de-upp-en-el-congreso-nndc-noticia/
- Andina, SAMU: https://andina.pe/agencia/noticia-en-caso-emergencia-como-opera-servicio-gratuito-del-samu-el-peru-1040231.aspx
- Andina, Central 911: https://andina.pe/agencia/noticia-central-911-atiende-exito-sus-primeras-llamadas-reales-durante-fase-pruebas-1076189.aspx
- Andina, niveles de emergencia: https://andina.pe/agencia/noticia-niveles-emergencia-conoce-normativa-establece-mecanismos-ante-desastres-962200.aspx
- El Peruano, SAMU 14 años: https://elperuano.pe/noticia/283695-entre-urgencias-y-emergencias-samu-cumple-hoy-14-anos-salvando-vidas
- La República, 911 (26-may-2026): https://larepublica.pe/sociedad/2026/05/26/mtc-ya-implemento-el-911-en-peru-se-realizaron-las-primeras-pruebas-reales-en-emergencias-427846
- La República, SAMU 2025: https://larepublica.pe/sociedad/2025/07/22/minsa-supera-las-100000-llamadas-por-emergencias-en-2025-usuarios-esperan-solo-2-minutos-para-respuesta-de-samu-evatia-1933778
- Infobae, números de emergencia (26-jun-2026): https://www.infobae.com/peru/2026/06/26/numeros-de-emergencia-en-peru-cuando-llamar-a-la-policia-bomberos-samu-linea-100-y-911/
- Caretas, cierres de vías (27-jun-2026): https://caretas.pe/sociedad/municipalidad-de-lima-cerrara-calles-y-avenidas-este-sabado-27-de-junio-por-convocatoria-de-marchas-revisa-el-mapa-de-desvios/
