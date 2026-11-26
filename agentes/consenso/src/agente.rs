//! El agente E7 en el bus de dominio: convierte eventos en comandos,
//! los replica con Raft y publica las decisiones confirmadas.
use crate::cluster::Cluster;
use crate::cruce::cruce_permitido;
use crate::despacho::{tipo_de, EstadoDeDespacho};
use crate::log::Comando;
use crate::nodo::ConfigRaft;
use lima_contratos::{
    Agente, AgenteId, Contexto, Evento, IncidenteId, Mensaje, TipoUnidad, Unidad, UnidadId,
};
use std::collections::{BTreeSet, VecDeque};

const ORIGEN: &str = "consenso";

/// Plazo para que la mayoría confirme un comando.
const PLAZO_MS: u64 = 3_000;

/// Fallas de la red de réplicas.
#[derive(Debug, Clone, PartialEq)]
pub enum FallaDeRed {
    CaeLider,
    Particion(Vec<Vec<usize>>),
    FinParticion,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FallaProgramada {
    pub t_s: f64,
    pub falla: FallaDeRed,
}

pub struct Consenso {
    cluster: Cluster,
    estado: EstadoDeDespacho,
    flota: Vec<Unidad>,
    fallas: VecDeque<FallaProgramada>,
    deficits_avisados: BTreeSet<(IncidenteId, TipoUnidad)>,
}

impl Default for Consenso {
    fn default() -> Self {
        Self::nuevo(5, 42)
    }
}

impl Consenso {
    pub fn nuevo(replicas: usize, semilla: u64) -> Self {
        let cluster = Cluster::nuevo(replicas, semilla, ConfigRaft::default());

        Self {
            cluster,
            estado: EstadoDeDespacho::default(),
            flota: Vec::new(),
            fallas: VecDeque::new(),
            deficits_avisados: BTreeSet::new(),
        }
    }

    /// Registra las unidades disponibles en el escenario.
    pub fn con_flota(mut self, flota: Vec<Unidad>) -> Self {
        self.flota = flota;
        self
    }

    /// Programa las fallas simuladas de Raft.
    pub fn con_fallas(mut self, mut fallas: Vec<FallaProgramada>) -> Self {
        fallas.sort_by(|a, b| a.t_s.total_cmp(&b.t_s));
        self.fallas = fallas.into();
        self
    }

    pub fn cluster(&self) -> &Cluster {
        &self.cluster
    }

    pub fn estado(&self) -> &EstadoDeDespacho {
        &self.estado
    }

    /// Sincroniza el reloj de Raft con el simulador.
    fn sincronizar(&mut self, ahora_s: f64) {
        while self.fallas.front().is_some_and(|f| f.t_s <= ahora_s) {
            let Some(programada) = self.fallas.pop_front() else {
                break;
            };

            self.cluster.avanzar_hasta(en_ms(programada.t_s));

            match programada.falla {
                FallaDeRed::CaeLider => {
                    self.cluster.tumbar_lider();
                }
                FallaDeRed::Particion(grupos) => {
                    self.cluster.particionar(&grupos);
                }
                FallaDeRed::FinParticion => {
                    self.cluster.sanar();
                }
            }
        }

        self.cluster.avanzar_hasta(en_ms(ahora_s));
    }

    /// Propone un comando mediante Raft.
    /// Aplica únicamente las entradas confirmadas.
    fn replicar(&mut self, comando: Comando) -> Vec<Evento> {
        let _ = self.cluster.proponer(comando, PLAZO_MS);
        self.aplicar_confirmadas()
    }

    /// Actualiza la máquina de estados con entradas confirmadas.
    fn aplicar_confirmadas(&mut self) -> Vec<Evento> {
        let nuevas = self.cluster.nuevas_confirmadas();

        let eventos: Vec<Evento> = nuevas
            .iter()
            .filter_map(|e| self.estado.aplicar(e))
            .collect();

        eventos.into_iter().map(|ev| self.completar(ev)).collect()
    }

    /// Completa el subtipo de ambulancia cuando se conoce.
    fn completar(&self, evento: Evento) -> Evento {
        let Evento::UnidadAsignada {
            unidad,
            incidente,
            plan_id,
            destino,
            ..
        } = evento
        else {
            return evento;
        };

        let tipo_ambulancia = self
            .flota
            .iter()
            .find(|u| u.id == unidad)
            .and_then(|u| u.tipo_ambulancia);

        Evento::UnidadAsignada {
            unidad,
            incidente,
            plan_id,
            destino,
            tipo_ambulancia,
        }
    }

    /// Gestiona una unidad averiada.
    /// Si existe reemplazo, solicita su reasignación por Raft.
    /// Si no existe, emite un aviso de déficit.
    fn al_averiarse(&mut self, unidad: &UnidadId, ctx: &Contexto) -> Vec<Evento> {
        // Evita procesar repetidamente la misma avería.
        if self.estado.averiadas.contains(unidad) {
            return Vec::new();
        }

        // Primero registra la avería mediante Raft.
        let mut salida = self.replicar(Comando::MarcarAveriada {
            unidad: unidad.clone(),
        });

        // No actuar si la avería no quedó confirmada.
        if !self.estado.averiadas.contains(unidad) {
            return salida;
        }

        // Buscar los incidentes atendidos por la unidad.
        for incidente in self.estado.incidentes_de(unidad) {
            if let Some(nueva) = self
                .estado
                .reemplazo(unidad, &incidente, &self.flota, ctx.mapa)
            {
                // Hay reemplazo: registrar nueva asignación.
                let comando = Comando::Reasignar {
                    incidente,
                    sale: unidad.clone(),
                    entra: nueva.id,
                };

                salida.extend(self.replicar(comando));
            } else if let Some(tipo) = tipo_de(unidad, &self.flota) {
                // No hay reemplazo: informar déficit.
                let clave = (incidente.clone(), tipo);

                if self.deficits_avisados.insert(clave) {
                    salida.push(Evento::Deficit {
                        incidente,
                        tipo,
                        pedidas: 1,
                        asignadas: 0,
                        faltan: 1,
                    });
                }
            }
        }

        salida
    }

    /// Comprueba las reglas de cruce de distrito.
    fn al_pedir_cruce(&mut self, evento: &Evento, ctx: &Contexto) -> Vec<Evento> {
        let Evento::SolicitudCruce {
            unidad,
            de,
            a,
            incidente,
            urgencia,
        } = evento
        else {
            return Vec::new();
        };

        let Some(tipo) = tipo_de(unidad, &self.flota) else {
            return Vec::new();
        };

        if !cruce_permitido(
            &ctx.doctrina.reglas.permitir_cruce_distrito,
            tipo,
            *urgencia,
            de,
            a,
        ) {
            return Vec::new();
        }

        self.replicar(Comando::AcordarCruce {
            unidad: unidad.clone(),
            de: de.clone(),
            a: a.clone(),
            incidente: incidente.clone(),
        })
    }
}

impl Agente for Consenso {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo(ORIGEN)
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::IncidenteReportado { .. }
                | Evento::UnidadAveriada { .. }
                | Evento::PlanAprobado { .. }
                | Evento::SolicitudCruce { .. }
                | Evento::UnidadAsignada { .. }
                | Evento::UnidadEn { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        if entrada.origen == ORIGEN {
            return Vec::new();
        }

        self.sincronizar(ctx.ahora_s);

        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => {
                self.replicar(Comando::RegistrarIncidente {
                    incidente: incidente.id.clone(),
                    nodo: incidente.nodo,
                    distrito: incidente.distrito.clone(),
                })
            }

            // Actualizar posición conocida de las unidades.
            Evento::UnidadEn { unidad, nodo, .. } => {
                if let Some(u) = self.flota.iter_mut().find(|u| &u.id == unidad) {
                    u.nodo = *nodo;
                }

                Vec::new()
            }

            Evento::UnidadAsignada {
                unidad, incidente, ..
            } => self.replicar(Comando::Asignar {
                incidente: incidente.clone(),
                unidad: unidad.clone(),
            }),

            Evento::PlanAprobado { plan_id } => {
                self.replicar(Comando::AprobarPlan { plan_id: *plan_id })
            }

            Evento::UnidadAveriada { unidad, .. } => self.al_averiarse(unidad, ctx),

            evento @ Evento::SolicitudCruce { .. } => self.al_pedir_cruce(evento, ctx),

            _ => Vec::new(),
        }
    }

    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        self.sincronizar(ctx.ahora_s);
        self.aplicar_confirmadas()
    }
}

fn en_ms(segundos: f64) -> u64 {
    (segundos * 1000.0).round().max(0.0) as u64
}
