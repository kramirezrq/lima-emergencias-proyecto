# Adaptador de voz y radio

Implementa los puertos existentes `TranscriptorDeVoz` e `InterpreteDeRadio`.
Dirección y credencial se leen del entorno; nunca de archivos del repositorio.

| Variable | Uso |
|---|---|
| `RADIO_API_BASE` | Base compatible, sin `/chat/completions` final. Debe corresponder al servicio compatible configurado por quien ejecute la prueba. |
| `RADIO_API_KEY` | Credencial propia del servicio autorizado. Obligatoria; no escribirla en argv, scripts, `.env` del repo ni registros. |
| `RADIO_MODELO_TEXTO` | Nombre del modelo configurado; el ensayo local registrado usó `qwen2.5:7b`. El valor por defecto para proveedores externos se conserva. |
| `RADIO_FORMATO_JSON` | `servidor` (defecto): solicita `response_format=json_object`; `prompt`: omite ese campo para puertas que no lo implementan. Un valor desconocido falla. |
| `RADIO_MODELO_VOZ` | Modelo ASR del proveedor configurado; no se presupone que un servicio de texto ofrezca ASR. |

**Ambos modos validan la salida como `ReporteBorrador`.** Omitir un campo de
transporte no permite texto arbitrario ni cambia contratos. El mensaje de la
unidad sigue separado de las instrucciones del sistema. Errores HTTP, JSON no
tipable y fallos de servicio no se convierten en decisiones de despacho/cierre.
No hay un bucle de reintento automático de inferencia en este adaptador.

`Servicio::nuevo` conserva su comportamiento anterior;
`.con_formato_json(false)` selecciona explícitamente la compatibilidad por prompt.
El límite por llamada sigue siendo15s. La política de salida/cuota/modelos sigue
perteneciendo al servicio configurado; este cliente no la modifica.

## Comprobaciones

- `cargo test --locked -p lima-adaptadores-voz-y-modelo`: sin modelo real; los
  tests HTTP levantan un servidor sintético de loopback y usan claves ficticias.
- La prueba de E10 `servicio_real` ya no usa `#[ignore]`; se incluye con el feature
  explícito `servicio-real`. **La suite por defecto no consume cuota y no acredita
  una llamada de IA real.**
- Prueba opcional de servicio real, sólo con autorización, servicio disponible y
  las variables requeridas configuradas exclusivamente en el entorno del proceso:
  `cargo test --locked -p agente-enlace-de-campo --features servicio-real --test servicio_real -- --nocapture --test-threads=1`.
  Activarla sin la configuración exigida falla: no retorna éxito por omisión.

La prueba real se restringe al endpoint local autorizado y al modelo indicado;
el cliente genérico conserva las bases configurables de los otros proveedores.
El repositorio no suministra un servicio ni una credencial para esta prueba.
No abrir puertos ni usar una credencial ajena para hacerla pasar. La credencial
se entrega sólo por entorno; se retira al terminar, incluso si la prueba falla.
La suite estudiantil ordinaria no requiere activar `servicio-real`.

## Límite de voz

El servicio de texto usado en el ensayo ofrecía `chat/completions`, **no**
`audio/transcriptions`. No se presupone que ambas rutas existan en todo servicio.
Esta integración conecta interpretación de radio al LLM real, no convierte
Qwen en un ASR. Los tests ordinarios de este adaptador usan el transcriptor grabado;
el cliente de voz externo anterior se conserva, pero no se ejecuta con esta
credencial del ensayo ni se acredita aquí como reconocimiento acústico real.
La medición ASR separada y sus reservas figuran en [el estado final](../../docs/ESTADO_FINAL.md).
