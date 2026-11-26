
use std::fs;
use std::path::Path;

use agente_admision::transcripcion::transcribir_audio;
use agente_admision::wer::calcular_wer;

fn main() {
    let carpeta = Path::new("agentes/admision/audios_prueba");

    // Buscar solamente los 20 audios nuevos de HeyGen.
    let mut audios: Vec<_> = fs::read_dir(carpeta)
        .expect("No se pudo abrir audios_prueba")
        .filter_map(Result::ok)
        .map(|archivo| archivo.path())
        .filter(|ruta| {
            ruta.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
                && ruta.file_stem()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("id="))
        })
        .collect();

    audios.sort();

    println!("Audios encontrados: {}", audios.len());

    if audios.len() != 20 {
        eprintln!("Se esperaban 20 audios de HeyGen.");
        return;
    }

    // Comprobar las referencias antes de llamar a Groq.
    for audio in &audios {
        let referencia = audio.with_extension("txt");

        if !referencia.is_file() {
            eprintln!("Falta la referencia: {}", referencia.display());
            return;
        }
    }

    let mut errores_totales = 0.0;
    let mut palabras_totales = 0usize;
    let mut evaluados = 0usize;

    for (i, audio) in audios.iter().enumerate() {
        println!("\n==========================");
        println!("Audio {} de 20", i + 1);
        println!("{}", audio.display());

        let referencia = audio.with_extension("txt");

        let original = fs::read_to_string(&referencia)
            .expect("No se pudo leer el TXT");

        let transcripcion = match transcribir_audio(audio) {
            Ok(texto) => texto,
            Err(error) => {
                eprintln!("Error de Whisper: {}", error);
                break;
            }
        };

        let wer = match calcular_wer(&original, &transcripcion) {
            Ok(valor) => valor,
            Err(error) => {
                eprintln!("Error al calcular WER: {}", error);
                break;
            }
        };

        let palabras = original.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| !p.is_empty())
            .count();

        errores_totales += wer / 100.0 * palabras as f64;
        palabras_totales += palabras;
        evaluados += 1;

        println!("WHISPER: {}", transcripcion);
        println!("WER: {:.2}%", wer);
    }

    println!("\n===== RESULTADOS =====");
    println!("Audios evaluados: {}/20", evaluados);

    if palabras_totales > 0 {
        let wer_global =
            errores_totales / palabras_totales as f64 * 100.0;

        println!("WER global: {:.2}%", wer_global);

        if evaluados == 20 {
            if wer_global <= 15.0 {
                println!("CUMPLE el umbral del 15%");
            } else {
                println!("NO CUMPLE el umbral del 15%");
            }
        } else {
            println!("Evaluacion incompleta.");
        }
    }
}
