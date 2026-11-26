//! Contenedor PCM permitido por el curso; no evalúa la calidad acústica ni reconoce voz.
pub(crate) fn valido(audio: &[u8]) -> bool {
    leer(audio).is_some()
}

fn entero(datos: &[u8], posicion: usize) -> Option<u32> {
    Some(u32::from_le_bytes(datos.get(posicion..posicion.checked_add(4)?)?.try_into().ok()?))
}

fn leer(audio: &[u8]) -> Option<()> {
    if audio.len() > 2 * 1024 * 1024 || audio.get(..4)? != b"RIFF" || audio.get(8..12)? != b"WAVE" {
        return None;
    }
    if usize::try_from(entero(audio, 4)?).ok()?.checked_add(8)? != audio.len() {
        return None;
    }
    let (mut posicion, mut formato, mut datos) = (12usize, false, None);
    while posicion < audio.len() {
        let etiqueta = audio.get(posicion..posicion.checked_add(4)?)?;
        let largo = usize::try_from(entero(audio, posicion.checked_add(4)?)?).ok()?;
        let inicio = posicion.checked_add(8)?;
        let final_chunk = inicio.checked_add(largo)?;
        let contenido = audio.get(inicio..final_chunk)?;
        if etiqueta == b"fmt " {
            if formato || !pcm(contenido) {
                return None;
            }
            formato = true;
        } else if etiqueta == b"data" {
            if datos.is_some() || largo % 2 != 0 {
                return None;
            }
            datos = Some(largo);
        }
        posicion = final_chunk.checked_add(largo % 2)?;
        if posicion > audio.len() {
            return None;
        }
    }
    if formato && (160_000..=640_000).contains(&datos?) {
        Some(())
    } else {
        None
    }
}

fn pcm(datos: &[u8]) -> bool {
    datos.len() >= 16 && datos[0..4] == [1, 0, 1, 0] // PCM, mono
        && entero(datos, 4) == Some(16_000) && entero(datos, 8) == Some(32_000)
        && datos[12..16] == [2, 0, 16, 0] // block align, bits por muestra
}
