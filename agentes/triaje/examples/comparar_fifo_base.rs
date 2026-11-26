//! Diagnóstico de H1; no mide rutas, llegada física ni razón de aproximación.
use agente_triaje::PriorizadorBase;
use lima_contratos::{Doctrina, Incidente, IncidenteId, NodoId, Tipo};
use lima_falsos::PriorizadorFifo;
use lima_simulador::{atender, resumir, Llegada};
use rand::{rngs::StdRng, Rng, SeedableRng};

fn llegadas(semilla: u64) -> Vec<Llegada> {
    let mut rng = StdRng::seed_from_u64(semilla);
    (0..12)
        .map(|i| Llegada {
            t: rng.random_range(0..=40) as f64,
            incidente: Incidente {
                id: IncidenteId::nuevo(&format!("INC-{i:02}")),
                tipo: Tipo::Medico,
                nodo: NodoId(1),
                distrito: "Surco".into(),
                gravedad: rng.random_range(1..=5),
                nivel_emergencia: 1,
                codigo_incendio: None,
                triaje: None,
                heridos: 0,
                demanda: Default::default(),
            },
        })
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))?;
    let e6 = PriorizadorBase::nuevo(&doctrina);
    println!("semilla,n,unidades,servicio_s,fifo_media_s,e6_media_s,fifo_ponderada_s,e6_ponderada_s,victoria_media,victoria_ponderada");
    for semilla in 1..=10 {
        let entrada = llegadas(semilla);
        let fifo = resumir(&atender(&entrada, 2, 60.0, &PriorizadorFifo)).ok_or("FIFO sin atenciones")?;
        let triaje = resumir(&atender(&entrada, 2, 60.0, &e6)).ok_or("E6 sin atenciones")?;
        println!(
            "{semilla},12,2,60,{:.6},{:.6},{:.6},{:.6},{},{}",
            fifo.espera_media_s,
            triaje.espera_media_s,
            fifo.espera_ponderada_s,
            triaje.espera_ponderada_s,
            triaje.espera_media_s + 1e-9 < fifo.espera_media_s,
            triaje.espera_ponderada_s + 1e-9 < fifo.espera_ponderada_s
        );
    }
    Ok(())
}
