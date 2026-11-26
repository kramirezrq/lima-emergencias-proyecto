//! Sesión única, incremental y observable, compartida por CLI y shellTauri.
use crate::{
    composicion, ActualizacionViva, Comandante, Datos, Decision, ErrorDeAguila, EstadoVivo,
    PuertoComandante, Reloj, ResumenVivo,
};
use lima_adaptadores_canales_tokio::{Configuracion, EjecucionViva, Ejecutor};
use lima_contratos::{Doctrina, MapaDeLima, Mensaje};
use lima_simulador::Escenario;
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{SystemTime, UNIX_EPOCH},
};
static SECUENCIA: AtomicU64 = AtomicU64::new(1);

pub struct SesionViva {
    pub(crate) id: String,
    pub(crate) revision: u64,
    pub(crate) escenario: Escenario,
    pub(crate) mapa: Arc<MapaDeLima>,
    pub(crate) doctrina: Arc<Doctrina>,
    pub(crate) motor: EjecucionViva,
    pub(crate) agentes: Vec<String>,
    pub(crate) omitidas: usize,
    pub(crate) corriendo: bool,
    pub(crate) velocidad: f64,
    pub(crate) fallada: bool,
}

impl SesionViva {
    pub async fn nueva(e: Escenario, datos: &Datos) -> Result<Self, ErrorDeAguila> {
        Self::con_datos(
            e,
            Arc::new(datos.mapa_escenarios.clone()),
            Arc::new(datos.doctrina.clone()),
            64,
        )
        .await
    }
    pub async fn con_datos(
        mut escenario: Escenario,
        mapa: Arc<MapaDeLima>,
        doctrina: Arc<Doctrina>,
        capacidad: usize,
    ) -> Result<Self, ErrorDeAguila> {
        composicion::comprobar(&escenario)?;
        mapa.validar()?;
        doctrina.validar()?;
        let actores = composicion::agentes(&escenario, &mapa)?;
        let agentes = actores.iter().map(|a| a.id().0).collect();
        // Los Sí/No guionados de los dorados NO son decisiones de la persona actual.
        let antes = escenario.entradas.len();
        escenario
            .entradas
            .retain(|m| !composicion::es_decision(&m.evento));
        let omitidas = antes - escenario.entradas.len();
        let mut config = Configuracion::nueva(escenario.tick_s, escenario.duracion_s);
        config.capacidad_bandeja = capacidad.max(1);
        let mut ejecutor = Ejecutor::nuevo(mapa.clone(), doctrina.clone(), config);
        for a in actores {
            ejecutor.registrar(a);
        }
        for m in escenario.entradas.iter().cloned() {
            ejecutor.inyectar(m);
        }
        let mut motor = ejecutor.iniciar()?;
        motor.avanzar(0.0).await?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let id = format!(
            "{}-{nanos}-{}",
            std::process::id(),
            SECUENCIA.fetch_add(1, Ordering::Relaxed)
        );
        Ok(Self {
            id,
            revision: 0,
            escenario,
            mapa,
            doctrina,
            motor,
            agentes,
            omitidas,
            corriendo: false,
            velocidad: 10.0,
            fallada: false,
        })
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn registro(&self) -> &[Mensaje] {
        self.motor.registro()
    }
    pub fn reloj(&self) -> Reloj {
        Reloj {
            t: self.motor.ahora_s(),
            duracion_s: self.escenario.duracion_s,
            velocidad: self.velocidad,
            corriendo: self.corriendo && !self.fallada,
            terminado: self.motor.terminada(),
        }
    }
    pub fn estado(&self) -> EstadoVivo {
        EstadoVivo {
            fallada: self.fallada,
            resumen: ResumenVivo {
                escenario: crate::sesion::resumen_de(
                    &self.escenario,
                    &self.mapa,
                    self.registro().len(),
                ),
                sesion_id: self.id.clone(),
                modo: "vivo",
                agentes: self.agentes.clone(),
                decisiones_omitidas: self.omitidas,
            },
            emitidos: self.registro().to_vec(),
            reloj: self.reloj(),
            revision: self.revision,
        }
    }
    pub(crate) fn comprobar(&self, id: &str) -> Result<(), ErrorDeAguila> {
        if id != self.id {
            return Err(ErrorDeAguila::SesionAntigua);
        }
        if self.fallada {
            return Err(ErrorDeAguila::ConfiguracionViva(
                "sesión fallada; reiniciar".into(),
            ));
        }
        Ok(())
    }
    pub(crate) fn paquete(&mut self, desde: usize) -> ActualizacionViva {
        if self.registro()[desde..]
            .iter()
            .any(|m| matches!(m.evento, lima_contratos::Evento::PlanPropuesto { .. }))
        {
            self.corriendo = false; // Esperar a la persona, no agotar el escenario mientras lee.
        }
        self.revision += 1;
        ActualizacionViva {
            sesion_id: self.id.clone(),
            revision: self.revision,
            desde,
            mensajes: self.registro()[desde..].to_vec(),
            reloj: self.reloj(),
        }
    }
    pub async fn decidir(
        &mut self,
        id: &str,
        decision: Decision,
    ) -> Result<ActualizacionViva, ErrorDeAguila> {
        self.comprobar(id)?;
        if self.motor.terminada() {
            return Err(ErrorDeAguila::ConfiguracionViva("sesión terminada".into()));
        }
        let ejecutar = matches!(&decision, Decision::Aprobar(_));
        let mut puerto = Comandante {
            reglas: &self.doctrina.reglas,
            registro: self.registro(),
            ahora_s: self.motor.ahora_s(),
        };
        let mensaje = puerto.decidir(decision)?;
        let desde = self.registro().len();
        if let Err(e) = self.motor.inyectar_actual(mensaje).await {
            self.fallada = true;
            self.corriendo = false;
            return Err(e.into());
        }
        if ejecutar {
            self.corriendo = true;
        } // El Sí inicia el reloj; el próximo tick mueve la unidad.
        Ok(self.paquete(desde))
    }
    pub async fn cerrar(self) -> Result<Vec<Mensaje>, ErrorDeAguila> {
        Ok(self.motor.cerrar().await?)
    }
}
