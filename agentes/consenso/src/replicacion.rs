//! Replicación del log y confirmación por mayoría (Raft §5.3 y §5.4).
use crate::nodo::{NodoRaft, Rol};
use crate::rpc::{Azar, Rpc, Sobre};

impl NodoRaft {
    /// El líder manda a cada réplica lo que le falta (o un latido si no le falta nada).
    pub fn replicar_a_todos(&self) -> Vec<Sobre> {
        self.otros().map(|para| self.replicar_a(para)).collect()
    }

    fn replicar_a(&self, para: usize) -> Sobre {
        let previo = self.siguiente[para] - 1;
        let entradas = self.log.desde(previo + 1);

        tracing::debug!(
            lider = self.id,
            replica = para,
            termino = self.termino,
            previo,
            entradas = entradas.len(),
            confirmado = self.confirmado,
            "Enviando replicación"
        );

        let rpc = Rpc::Agregar {
            termino: self.termino,
            previo,
            termino_previo: self.log.termino_en(previo).unwrap_or(0),
            entradas,
            confirmado: self.confirmado,
        };

        Sobre {
            de: self.id,
            para,
            rpc,
        }
    }

    pub(crate) fn al_agregar(&mut self, de: usize, rpc: Rpc, azar: &mut Azar) -> Vec<Sobre> {
        let Rpc::Agregar {
            termino,
            previo,
            termino_previo,
            entradas,
            confirmado,
        } = rpc
        else {
            return Vec::new();
        };

        tracing::debug!(
            replica = self.id,
            lider = de,
            termino,
            entradas = entradas.len(),
            "Replicación recibida"
        );

        let responder = |nodo: &Self, exito: bool, coincide: usize| {
            vec![Sobre {
                de: nodo.id,
                para: de,
                rpc: Rpc::RespuestaAgregar {
                    termino: nodo.termino,
                    exito,
                    coincide,
                },
            }]
        };
        if termino < self.termino {
            return responder(self, false, 0);
        }
        // Hay un líder legítimo en este término: un candidato se rinde.
        self.rol = Rol::Seguidor;
        self.reiniciar_espera(azar);

        if self.log.termino_en(previo) != Some(termino_previo) {
            tracing::debug!(
                replica = self.id,
                lider = de,
                previo,
                termino_previo,
                "Log no coincide; se rechaza replicación"
            );

            return responder(self, false, 0);
        }

        let cantidad_entradas = entradas.len();
        let coincide = previo + cantidad_entradas;

        self.log.fusionar(previo, entradas);
        self.confirmado = self.confirmado.max(confirmado.min(coincide));

        tracing::debug!(
            replica = self.id,
            lider = de,
            termino,
            entradas = cantidad_entradas,
            coincide,
            confirmado = self.confirmado,
            "Log de réplica actualizado"
        );

        responder(self, true, coincide)
    }

    pub(crate) fn al_responder_agregar(
        &mut self,
        de: usize,
        termino: u64,
        exito: bool,
        coincide: usize,
    ) -> Vec<Sobre> {
        if !self.es_lider() || termino != self.termino {
            return Vec::new();
        }

        tracing::debug!(
            lider = self.id,
            replica = de,
            termino,
            exito,
            coincide,
            "Respuesta de replicación"
        );

        if !exito {
            let anterior = self.siguiente[de];

            self.siguiente[de] = self.siguiente[de].saturating_sub(1).max(1);

            tracing::warn!(
                lider = self.id,
                replica = de,
                anterior,
                siguiente = self.siguiente[de],
                "Replicación rechazada; retrocediendo en el log"
            );

            return vec![self.replicar_a(de)];
        }

        self.coincide[de] = self.coincide[de].max(coincide);
        self.siguiente[de] = self.coincide[de] + 1;

        tracing::debug!(
            lider = self.id,
            replica = de,
            coincide = self.coincide[de],
            siguiente = self.siguiente[de],
            "Réplica sincronizada"
        );

        self.avanzar_confirmado();

        Vec::new()
    }

    /// Confirma el mayor índice que la mayoría ya tiene, solo si es del término actual (§5.4.2).
    fn avanzar_confirmado(&mut self) {
        for indice in (self.confirmado + 1..=self.log.ultimo_indice()).rev() {
            if self.log.termino_en(indice) != Some(self.termino) {
                continue;
            }
            let copias = self.coincide.iter().filter(|c| **c >= indice).count();

            if copias >= self.mayoria() {
                self.confirmado = indice;

                tracing::info!(
                    nodo = self.id,
                    termino = self.termino,
                    indice,
                    copias,
                    mayoria = self.mayoria(),
                    "Entrada confirmada por mayoría"
                );

                return;
            }
        }
    }
}
