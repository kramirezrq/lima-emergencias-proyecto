
use std::path::Path;

use agente_admision::transcripcion::transcribir_audio;
use agente_admision::extraccion::extraer_con_reintentos;

/// Respuesta simulada para probar el flujo del incendio.
/// No sustituye a la extracción real con Muse Spark.
fn extractor_simulado(texto: &str) -> Result<String, String> {
    let texto = texto.to_lowercase();

    if texto.contains("incendio") && texto.contains("primavera") {
        Ok(r#"{
            "tipo": "incendio",
            "via": "Av. Primavera, cuadra 20",
            "nodo": null,
            "gravedad": 4,
            "nivel_emergencia": 1,
            "heridos": 2
        }"#.to_string())
    } else {
        Err("El ejemplo solo reconoce el incendio de Primavera".into())
    }
}

fn main() {
    let audio = Path::new(
        "agentes/admision/audios_prueba/incendio_01.wav"
    );

    println!("PASO 1: Transcribiendo audio...");

    let texto = match transcribir_audio(audio) {
        Ok(texto) => texto,
        Err(error) => {
            eprintln!("Error de transcripción: {}", error);
            return;
        }
    };

    println!("\nPASO 2: Texto obtenido:");
    println!("{}", texto);

    println!("\nPASO 3: Extracción simulada...");

    let resultado = extraer_con_reintentos(|| {
        extractor_simulado(&texto)
    });

    match resultado {
        Ok(borrador) => {
            println!("\nPASO 4: IncidenteBorrador:");
            println!("{:#?}", borrador);
        }
        Err(error) => {
            eprintln!("Error al extraer: {}", error);
        }
    }
}
