mod comun;
use agente_serenazgo::Serenazgo;
use comun::*;
use lima_contratos::*;
use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};
#[derive(Clone)]
struct Captura(Arc<Mutex<Vec<u8>>>);
impl Write for Captura {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[test]
fn orden_sin_ruta_se_consulta_y_traza_sin_publicar_movimiento_ni_falsa_averia() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut s = Serenazgo::con_flota(territorio(), vec![unidad("SER-A", 0), unidad("SER-Z", 6)]);
    s.manejar(&reporte("I-1", 6), &ctx);
    for a in &mapa.aristas {
        s.manejar(
            &mensaje(
                0.0,
                Evento::CalleCerrada {
                    arista: a.id,
                    motivo: "cierre de prueba".into(),
                    emisor: Emisor::Mml,
                    latencia_s: 0.0,
                    confiabilidad: 1.0,
                },
            ),
            &ctx,
        );
    }
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let copia = bytes.clone();
    let sub = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Captura(copia.clone()))
        .finish();
    let orden = mensaje(
        0.0,
        Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-A"),
            incidente: IncidenteId::nuevo("I-1"),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        },
    );
    let salida = tracing::subscriber::with_default(sub, || s.manejar(&orden, &ctx));
    assert!(salida.is_empty());
    assert!(s.ocupada(&UnidadId::nuevo("SER-Z")));
    assert!(!s.ocupada(&UnidadId::nuevo("SER-A")));
    let aviso = s.ultimo_aviso().unwrap();
    assert_eq!(aviso.unidad.0, "SER-A");
    assert_eq!(aviso.incidente.0, "I-1");
    assert!(aviso.causa.contains("sin ruta"));
    let texto = String::from_utf8(bytes.lock().unwrap().clone()).unwrap();
    assert!(texto.contains("orden_no_ejecutable") && texto.contains("SER-A") && texto.contains("I-1"));
    assert!(s.tomar_aviso().is_some());
    assert!(s.ultimo_aviso().is_none());
}
