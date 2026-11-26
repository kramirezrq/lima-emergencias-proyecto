use super::*;
fn lista() -> Vec<Value> {
    (0..20)
        .map(|i| json!({"id":format!("m{i}"),"wav":format!("m{i}.wav"),"referencia":"llamada sintetica"}))
        .collect()
}
fn contenedor(marca: u8) -> Vec<u8> {
    let n = 160000u32;
    let mut b = b"RIFF".to_vec();
    b.extend((n + 36).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend([1, 0, 1, 0]);
    b.extend(16000u32.to_le_bytes());
    b.extend(32000u32.to_le_bytes());
    b.extend([2, 0, 16, 0]);
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    b.resize(44 + n as usize, 0);
    b[44] = marca;
    b
}
#[test]
fn veinte_ids_con_el_mismo_contenido_no_son_veinte_audios() {
    assert!(validar_muestras(&lista(), |_| Ok(contenedor(0)))
        .unwrap_err()
        .to_string()
        .contains("contenido de audio repetido"));
}
#[test]
fn ids_rutas_o_referencias_invalidas_fallan_antes_de_cargar() {
    for campo in ["id", "wav", "referencia"] {
        let mut v = lista();
        v[1][campo] = if campo == "referencia" { json!("!!!") } else { v[0][campo].clone() };
        assert!(validar_muestras(&v, |_| panic!("no debe cargar ni invocar servicios")).is_err());
    }
}
#[test]
fn formatos_invalidos_se_rechazan_sin_ningun_motor() {
    assert!(validar_muestras(&lista(), |_| Ok(b"no WAV".to_vec())).is_err());
}
#[test]
fn veinte_contenedores_distintos_validan_solo_el_preflight_no_wer() {
    let mut i = 0;
    assert!(validar_muestras(&lista(), |_| {
        i += 1;
        Ok(contenedor(i))
    })
    .is_ok());
    assert_eq!(i, 20);
}
