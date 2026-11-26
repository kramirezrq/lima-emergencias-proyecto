//! Consola de la misma sesión usada por el shell. Comandos JSON por línea, sin autoaprobador.
use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, Decision, SesionViva};
use lima_contratos::PlanId;
use serde::Deserialize;
use std::io::{self, BufRead};

#[derive(Deserialize)]
#[serde(tag = "accion", rename_all = "snake_case", deny_unknown_fields)]
enum Orden {
    Avanzar { sesion_id: String, dt: f64 },
    Aprobar { sesion_id: String, plan_id: u32 },
    Rechazar { sesion_id: String, plan_id: u32, motivo: String },
    Invalidar { sesion_id: String, plan_id: u32, motivo: String },
    Reiniciar { sesion_id: String },
    Estado,
    Cerrar,
}
fn imprimir(v: impl serde::Serialize) {
    println!("{}", serde_json::to_string(&v).expect("DTO válido"));
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let nombre = std::env::args().nth(1).unwrap_or_else(|| "aguila_aprobacion_humana".into());
    let datos = Datos::incluidos()?;
    let e = buscar_vivo(&Catalogo::incluido()?, &nombre)?;
    let mut s = SesionViva::nueva(e, &datos).await?;
    imprimir(s.estado());
    for linea in io::stdin().lock().lines() {
        let orden = match serde_json::from_str::<Orden>(&linea?) {
            Ok(o) => o,
            Err(e) => {
                imprimir(serde_json::json!({"error":e.to_string()}));
                continue;
            }
        };
        let r = match orden {
            Orden::Avanzar { sesion_id, dt } => s.avanzar(&sesion_id, dt).await,
            Orden::Aprobar { sesion_id, plan_id } => {
                s.decidir(&sesion_id, Decision::Aprobar(PlanId(plan_id))).await
            }
            Orden::Rechazar { sesion_id, plan_id, motivo } => {
                s.decidir(&sesion_id, Decision::Rechazar(PlanId(plan_id), motivo)).await
            }
            Orden::Invalidar { sesion_id, plan_id, motivo } => {
                s.decidir(&sesion_id, Decision::Invalidar(PlanId(plan_id), motivo)).await
            }
            Orden::Reiniciar { sesion_id } => {
                match s.reiniciar(&sesion_id).await {
                    Ok(()) => imprimir(s.estado()),
                    Err(e) => imprimir(serde_json::json!({"error":e.to_string()})),
                };
                continue;
            }
            Orden::Estado => {
                imprimir(s.estado());
                continue;
            }
            Orden::Cerrar => break,
        };
        match r {
            Ok(p) => imprimir(p),
            Err(e) => imprimir(serde_json::json!({"error":e.to_string()})),
        };
    }
    let registro = s.cerrar().await?;
    imprimir(serde_json::json!({"cerrada":true,"mensajes":registro.len()}));
    Ok(())
}
