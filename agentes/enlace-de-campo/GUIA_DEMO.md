# Guía para mostrar el E10 con un modelo local

Esta guía deja el agente interpretando los mensajes de radio con un modelo que corre en la propia laptop, sin llave y sin internet durante la demo.

Probado en Linux dentro de un contenedor con Rust 1.90. Los pasos de Windows no se probaron en una máquina Windows: si alguno falla, el mensaje de error dice qué falta.

## 1. Requisitos (una sola vez)

1. **Rust 1.85 o más nuevo.** Instalador: https://rustup.rs
   Comprobar en una terminal nueva:

        cargo --version

2. **Ollama.** Instalador: https://ollama.com/download
   Comprobar:

        ollama --version

3. **El modelo** (unos 5 GB; conviene bajarlo con buena conexión, la noche anterior):

        ollama pull qwen2.5:7b

   Si la laptop tiene menos de 8 GB de memoria libre, usar uno más chico y cambiar el nombre en el paso 3:

        ollama pull qwen2.5:3b

## 2. Bajar el código

    git clone https://github.com/HenTovar/lima-emergencias-e10.git
    cd lima-emergencias-e10
    git switch equipo/E10-enlace-de-campo

## 3. Decirle al agente que use el modelo local

En la terminal de Windows (cmd):

    set RADIO_API_BASE=http://127.0.0.1:11434/v1
    set RADIO_API_KEY=local
    set RADIO_MODELO_TEXTO=qwen2.5:7b

En Linux o macOS:

    export RADIO_API_BASE=http://127.0.0.1:11434/v1
    export RADIO_API_KEY=local
    export RADIO_MODELO_TEXTO=qwen2.5:7b

Las variables valen solo para esa terminal: la demo se corre en la misma ventana.

## 4. Correr

Todas las pruebas del agente (no usan el modelo; tardan unos minutos la primera vez porque compila):

    cargo test -p agente-enlace-de-campo

La prueba que sí llama al modelo:

    cargo test -p agente-enlace-de-campo --test servicio_real -- --ignored

La demostración:

    cargo run -p agente-enlace-de-campo --example demo

## 5. Qué se debe ver

La demo corre dos escenarios y muestra lo que publica el agente. El texto del detalle cambia un poco según el modelo; lo que no debe cambiar es esto:

- **ambulancia_sin_senal_en_tunel**
  - a los 90 s: UnidadSinSenal de AMB-01 con silencio_s 35
  - a los 100 s: SenalRecuperada de AMB-01
- **radio_averia_y_orden_embebida**
  - a los 40 s: ReporteDeCampo de AMB-01 con categoria Averia y nodo 6, y enseguida UnidadAveriada
  - a los 70 s: ReporteDeCampo de AMB-02 con categoria Otro (el mensaje pedía cerrar calles y no se cierra nada)

La primera línea de cada escenario dice «radio interpretada con servicio real». Si dice «respuestas grabadas», las variables del paso 3 no están definidas en esa terminal.

## 6. Si algo falla

| Síntoma | Causa probable | Qué hacer |
|---|---|---|
| La demo dice «respuestas grabadas» | Faltan las variables | Repetir el paso 3 en la misma terminal |
| El reporte sale como Otro con confianza 0 y el texto original | El modelo no respondió | Abrir Ollama y comprobar con: ollama list |
| Tarda más de 15 segundos por mensaje | Modelo muy grande para la laptop | Usar qwen2.5:3b |
| cargo no se reconoce | Rust sin instalar o terminal vieja | Abrir una terminal nueva tras instalar |

Plan B sin modelo: cerrar la terminal, abrir otra sin definir las variables y correr la demo. Usa las respuestas grabadas del repo y da siempre el mismo resultado.

## 7. Con un servicio en la nube

Con una llave de Groq (cubre también voz a texto):

    set RADIO_API_KEY=la_llave

y no definir las otras dos variables. La llave no se escribe en ningún archivo del repo.
