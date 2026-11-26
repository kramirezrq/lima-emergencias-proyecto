fn main() {
    let r = prueba_ambulancia_clinicas_reales::ejecutar(true, true, false, true);
    assert!(r.registro.iter().any(|m| matches!(m.evento, lima_contratos::Evento::CamaReservada { .. })));
    println!("Escenario real E1/E9: {} eventos", r.registro.len());
}
