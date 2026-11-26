
use std::fs;
use std::path::Path;

use agente_admision::transcripcion::transcribir_audio;
use agente_admision::wer::calcular_wer;

fn main() {
    let ruta_audio = Path::new(
        "agentes/admision/audios_prueba/id=888810399cd44816b611b9c7b2900714.wav"
    );

    let ruta_referencia =
        "agentes/admision/audios_prueba/id=888810399cd44816b611b9c7b2900714.txt";

    println!("Enviando audio a Groq Whisper...");

    match transcribir_audio(ruta_audio) {
        Ok(texto) => {
            println!("\nTRANSCRIPCION DE WHISPER:");
            println!("{}", texto);

            let referencia = fs::read_to_string(ruta_referencia)
                .expect("No se pudo leer la referencia");

            println!("\nTEXTO ORIGINAL:");
            println!("{}", referencia);

            
            match calcular_wer(&referencia, &texto) {
                Ok(wer) => {
                    println!("\nWER: {:.2}%", wer);

                    if wer <= 15.0 {
                        println!("Cumple el umbral del 15% en este audio");
                    } else {
                        println!("Supera el umbral del 15%");
                    }
                }
                Err(error) => eprintln!("Error de WER: {}", error),
            }
        }
        Err(error) => eprintln!("Error al transcribir: {}", error),
    }
}
