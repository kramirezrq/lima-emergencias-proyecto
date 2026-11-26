//! Una réplica de la central: roles, términos y elección de líder (Raft §5.2).
use crate::log::{Comando, Entrada, Log};
use crate::rpc::{Azar, Rpc, Sobre};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rol {
    Seguidor,
    Candidato,
    Lider,
}

/// Tiempos en milisegundos simulados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigRaft {
    pub latido_ms: u64,
    pub eleccion_min_ms: u64,
    pub eleccion_max_ms: u64,
    /// Todas las réplicas arrancan con el mismo timeout: provoca un voto dividido en el término 1.
    pub timeouts_iguales: bool,
}

impl Default for ConfigRaft {
    fn default() -> Self {
        Self {
            latido_ms: 50,
            eleccion_min_ms: 150,
            eleccion_max_ms: 300,
            timeouts_iguales: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NodoRaft {
    pub id: usize,
    pub(crate) total: usize,
    pub(crate) config: ConfigRaft,
    pub rol: Rol,
    pub termino: u64,
    pub(crate) voto_para: Option<usize>,
    pub log: Log,
    pub confirmado: usize,
    pub(crate) espera_ms: u64,
    pub(crate) timeout_ms: u64,
    votos: BTreeSet<usize>,
    pub(crate) siguiente: Vec<usize>,
    pub(crate) coincide: Vec<usize>,
}

impl NodoRaft {
    pub fn nuevo(id: usize, total: usize, config: ConfigRaft, azar: &mut Azar) -> Self {
        let timeout_ms = if config.timeouts_iguales {
            config.eleccion_min_ms
        } else {
            sortear(&config, azar)
        };
        Self {
            id,
            total,
            config,
            rol: Rol::Seguidor,
            termino: 0,
            voto_para: None,
            log: Log::default(),
            confirmado: 0,
            espera_ms: 0,
            timeout_ms,
            votos: BTreeSet::new(),
            siguiente: vec![1; total],
            coincide: vec![0; total],
        }
    }

    pub fn es_lider(&self) -> bool {
        self.rol == Rol::Lider
    }

    pub(crate) fn mayoria(&self) -> usize {
        self.total / 2 + 1
    }

    pub(crate) fn otros(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.total).filter(move |p| *p != self.id)
    }

    /// Avanza el reloj de la réplica `dt_ms`.
    pub fn tick(&mut self, dt_ms: u64, azar: &mut Azar) -> Vec<Sobre> {
        self.espera_ms += dt_ms;
        if self.es_lider() {
            if self.espera_ms < self.config.latido_ms {
                return Vec::new();
            }
            self.espera_ms = 0;
            return self.replicar_a_todos();
        }
        if self.espera_ms < self.timeout_ms {
            return Vec::new();
        }
        self.iniciar_eleccion(azar)
    }

    fn iniciar_eleccion(&mut self, azar: &mut Azar) -> Vec<Sobre> {
        self.termino += 1;
        self.rol = Rol::Candidato;
        self.voto_para = Some(self.id);
        self.votos = BTreeSet::from([self.id]);
        self.reiniciar_espera(azar);
        tracing::info!(nodo = self.id, termino = self.termino, "Inicio de elección");
        if self.votos.len() >= self.mayoria() {
            return self.ganar();
        }
        let rpc = Rpc::SolicitudVoto {
            termino: self.termino,
            ultimo_indice: self.log.ultimo_indice(),
            ultimo_termino: self.log.ultimo_termino(),
        };
        self.otros()
            .map(|para| Sobre {
                de: self.id,
                para,
                rpc: rpc.clone(),
            })
            .collect()
    }

    /// La réplica vuelve tras una caída: conserva término, voto y log (estado persistente)
    /// y arranca como seguidora, con un timeout nuevo.
    pub fn reanudar(&mut self, azar: &mut Azar) {
        self.rol = Rol::Seguidor;
        self.reiniciar_espera(azar);
    }

    pub(crate) fn reiniciar_espera(&mut self, azar: &mut Azar) {
        self.espera_ms = 0;
        self.timeout_ms = sortear(&self.config, azar);
    }

    /// Punto de entrada de todo RPC que llega a esta réplica.
    pub fn recibir(&mut self, sobre: Sobre, azar: &mut Azar) -> Vec<Sobre> {
        if sobre.rpc.termino() > self.termino {
            self.termino = sobre.rpc.termino();
            self.rol = Rol::Seguidor;
            self.voto_para = None;
        }
        match sobre.rpc {
            Rpc::SolicitudVoto {
                termino,
                ultimo_indice,
                ultimo_termino,
            } => self.al_pedir_voto(sobre.de, termino, ultimo_indice, ultimo_termino, azar),
            Rpc::Voto { termino, concedido } => self.al_recibir_voto(sobre.de, termino, concedido),
            rpc @ Rpc::Agregar { .. } => self.al_agregar(sobre.de, rpc, azar),
            Rpc::RespuestaAgregar {
                termino,
                exito,
                coincide,
            } => self.al_responder_agregar(sobre.de, termino, exito, coincide),
        }
    }

    fn al_pedir_voto(
        &mut self,
        de: usize,
        termino: u64,
        indice: usize,
        ultimo: u64,
        azar: &mut Azar,
    ) -> Vec<Sobre> {
        let libre = self.voto_para.is_none() || self.voto_para == Some(de);
        let concedido =
            termino == self.termino && libre && self.log.candidato_al_dia(indice, ultimo);
        if concedido {
            self.voto_para = Some(de);
            self.reiniciar_espera(azar);
        }

        tracing::debug!(
            votante = self.id,
            candidato = de,
            termino = self.termino,
            concedido = concedido,
            "Respuesta de voto"
        );

        vec![Sobre {
            de: self.id,
            para: de,
            rpc: Rpc::Voto {
                termino: self.termino,
                concedido,
            },
        }]
    }

    fn al_recibir_voto(&mut self, de: usize, termino: u64, concedido: bool) -> Vec<Sobre> {
        if self.rol != Rol::Candidato || termino != self.termino || !concedido {
            return Vec::new();
        }
        self.votos.insert(de);

        tracing::debug!(
            nodo = self.id,
            desde = de,
            termino = self.termino,
            votos = self.votos.len(),
            "Voto recibido"
        );

        if self.votos.len() < self.mayoria() {
            return Vec::new();
        }
        self.ganar()
    }

    /// Se vuelve líder y agrega una entrada `Nada` del término nuevo (Raft §8).
    fn ganar(&mut self) -> Vec<Sobre> {
        self.rol = Rol::Lider;
        tracing::info!(
            nodo = self.id,
            termino = self.termino,
            votos = self.votos.len(),
            mayoria = self.mayoria(),
            "Nuevo líder elegido"
        );

        self.espera_ms = 0;
        self.siguiente = vec![self.log.ultimo_indice() + 1; self.total];
        self.coincide = vec![0; self.total];
        self.proponer(Comando::Nada);
        self.replicar_a_todos()
    }

    /// Solo el líder acepta comandos. Devuelve el índice donde quedó la entrada.
    pub fn proponer(&mut self, comando: Comando) -> Option<usize> {
        if !self.es_lider() {
            return None;
        }
        let indice = self.log.agregar(Entrada {
            termino: self.termino,
            comando,
        });
        self.coincide[self.id] = indice;
        if self.total == 1 {
            self.confirmado = indice;
        }
        Some(indice)
    }
}

fn sortear(config: &ConfigRaft, azar: &mut Azar) -> u64 {
    azar.entre(config.eleccion_min_ms, config.eleccion_max_ms)
}
