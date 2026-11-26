//! Las reglas de E9: qué pasa con cada pedido, llegada, vencimiento y alta.
//! Todo pedido termina en reservar, derivar o esperar. No existe el rechazo (Ley 27604).
use crate::derivacion::{elegir_destino, motivo};
use crate::espera::ListaDeEspera;
use crate::politica::{gravedad, Politica};
use crate::red::RedDeClinicas;
use crate::reservas::{EstadoReserva, LibroDeReservas, Paciente, Reserva};
use crate::salida::Salida;
use crate::unidades::SeguimientoDeUnidades;
use lima_contratos::{CamaId, ClinicaId, Especialidad, NodoId, UnidadId};
use tracing::{debug, info, warn};

/// Lo que E9 decide ante un pedido. A propósito no hay variante «rechazado».
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Reservada {
        clinica: ClinicaId,
        cama: CamaId,
    },
    Derivada {
        de: ClinicaId,
        a: ClinicaId,
    },
    /// Pedido repetido: el paciente ya tiene una cama igual o más grave.
    YaAtendida,
    /// Toda la red está llena: queda en la lista de espera.
    EnEspera,
}

#[derive(Debug, Clone)]
pub struct Estado {
    pub red: RedDeClinicas,
    pub libro: LibroDeReservas,
    pub espera: ListaDeEspera,
    pub unidades: SeguimientoDeUnidades,
    pub politica: Politica,
}

impl Estado {
    pub fn nuevo(red: RedDeClinicas, politica: Politica) -> Self {
        Self { red, libro: Default::default(), espera: Default::default(), unidades: Default::default(), politica }
    }

    /// Clínica a la que va el pedido: derivación previa > destino asignado > la más cercana > la primera.
    pub fn origen(&self, p: &Paciente) -> ClinicaId {
        let en_red = |c: &&ClinicaId| self.red.get(c).is_ok();
        if let Some(c) = self.libro.derivado_a(p).filter(en_red) {
            return c.clone();
        }
        if let Some(c) = self.unidades.destino(&p.unidad).filter(en_red) {
            return c.clone();
        }
        let cercana = self.unidades.ultimo_nodo(&p.unidad).and_then(|n| self.red.mas_cercana_a(n));
        cercana.unwrap_or_else(|| self.red.primera()).id.clone()
    }

    pub fn atender(
        &mut self,
        p: Paciente,
        e: Especialidad,
        riesgo_vital: bool,
        ahora: f64,
        s: &mut Salida,
    ) -> Decision {
        let anterior = self.libro.de(&p).cloned();
        if let Some(r) = anterior.as_ref().filter(|r| gravedad(r.especialidad) >= gravedad(e)) {
            if let EstadoReserva::Retenida { .. } = r.estado {
                // el pedido que llega tras la derivación confirma la cama guardada
                self.libro.cambiar_estado(&p, EstadoReserva::Reservada { vence_s: ahora + self.politica.llegada_s });
                s.cama_reservada(&r.clinica, &r.cama, &p.incidente);
                info!(paciente = %p, clinica = %r.clinica, cama = %r.cama, "retención confirmada");
                return Decision::Reservada { clinica: r.clinica.clone(), cama: r.cama.clone() };
            }
            debug!(paciente = %p, "pedido repetido");
            return Decision::YaAtendida;
        }
        let decision = self.buscar(&p, e, ahora, s);
        if decision == Decision::EnEspera {
            // si tenía una cama menos grave, la conserva mientras espera la mejor
            self.espera.agregar(p.clone(), e, riesgo_vital, ahora);
            warn!(paciente = %p, riesgo_vital, especialidad = ?e, "toda la red llena: en espera");
        } else {
            self.espera.quitar(&p);
            if let Some(vieja) = anterior {
                self.soltar(&vieja, s);
            }
        }
        decision
    }

    fn buscar(&mut self, p: &Paciente, e: Especialidad, ahora: f64, s: &mut Salida) -> Decision {
        let origen = self.origen(p);
        self.libro.visitar(p, &origen);
        let camas = match self.red.get(&origen) {
            Ok(c) => c.camas.clone(),
            Err(error) => {
                warn!(%error, "origen fuera de la red");
                return Decision::EnEspera;
            }
        };
        if let Some(cama) = camas.tomar(e) {
            let estado = EstadoReserva::Reservada { vence_s: ahora + self.politica.llegada_s };
            self.reservar(p, &origen, &cama, e, estado);
            s.cama_reservada(&origen, &cama, &p.incidente);
            s.cambio(&origen);
            return Decision::Reservada { clinica: origen, cama };
        }
        loop {
            let visitadas = self.libro.visitadas(p);
            let Some(a) = elegir_destino(&self.red, &origen, e, &visitadas) else { return Decision::EnEspera };
            let Some(cama) = self.red.get(&a).ok().and_then(|c| c.camas.tomar(e)) else {
                self.libro.visitar(p, &a); // otro se adelantó: no se vuelve a intentar ahí
                continue;
            };
            let estado = EstadoReserva::Retenida { vence_s: ahora + self.politica.retencion_s };
            self.reservar(p, &a, &cama, e, estado);
            self.libro.derivar(p, &a);
            s.derivacion(&origen, &a, motivo(e, &visitadas));
            s.cambio(&a);
            info!(paciente = %p, de = %origen, a = %a, cama = %cama, "derivado con cama retenida");
            return Decision::Derivada { de: origen, a };
        }
    }

    fn reservar(&mut self, p: &Paciente, clinica: &ClinicaId, cama: &CamaId, e: Especialidad, estado: EstadoReserva) {
        let reserva = Reserva { clinica: clinica.clone(), cama: cama.clone(), especialidad: e, estado };
        info!(paciente = %p, clinica = %clinica, cama = %cama, estado = ?estado, "cama tomada");
        self.libro.anotar(p.clone(), reserva);
    }

    fn soltar(&mut self, r: &Reserva, s: &mut Salida) {
        match self.red.get(&r.clinica).map(|c| c.camas.soltar(&r.cama)) {
            Ok(Ok(())) => s.cambio(&r.clinica),
            Ok(Err(error)) | Err(error) => warn!(%error, "no se pudo soltar la cama"),
        }
    }

    /// `UnidadEn`: si llegó (restante ≈ 0) al nodo de la clínica donde tiene cama, queda Ocupada.
    pub fn llegada(&mut self, unidad: &UnidadId, nodo: NodoId, restante_m: f64, ahora: f64, s: &mut Salida) {
        self.unidades.vista_en(unidad, nodo);
        if restante_m > 1.0 {
            return;
        }
        let clinicas: Vec<ClinicaId> = self.red.iter().filter(|c| c.nodo == Some(nodo)).map(|c| c.id.clone()).collect();
        for c in clinicas {
            let Some(p) = self.libro.en_camino(unidad, &c) else { continue };
            let Some(r) = self.libro.de(&p).cloned() else { continue };
            if let EstadoReserva::Retenida { .. } = r.estado {
                s.cama_reservada(&r.clinica, &r.cama, &p.incidente); // llegó sin confirmar: se confirma aquí
            }
            let alta_s = ahora + self.politica.estancia_s(r.especialidad);
            self.libro.cambiar_estado(&p, EstadoReserva::Ocupada { alta_s });
            info!(paciente = %p, clinica = %c, cama = %r.cama, "paciente ingresó");
        }
    }

    /// Libera lo vencido y las altas; cada cama libre se ofrece primero a la lista de espera.
    pub fn liberar_terminadas(&mut self, ahora: f64, s: &mut Salida) {
        for p in self.libro.terminadas(ahora) {
            let Some(r) = self.libro.quitar(&p) else { continue };
            info!(paciente = %p, clinica = %r.clinica, cama = %r.cama, estado = ?r.estado, "cama liberada");
            self.soltar(&r, s);
            self.ofrecer(&r.clinica, r.especialidad, ahora, s);
        }
    }

    fn ofrecer(&mut self, clinica: &ClinicaId, e: Especialidad, ahora: f64, s: &mut Salida) {
        let Ok(camas) = self.red.get(clinica).map(|c| c.camas.clone()) else { return };
        if camas.libres().de(e) == 0 {
            return;
        }
        let Some(turno) = self.espera.siguiente_para(e) else { return };
        let Some(cama) = camas.tomar(e) else { return };
        let p = turno.paciente;
        if let Some(vieja) = self.libro.quitar(&p) {
            self.soltar(&vieja, s);
        }
        self.libro.visitar(&p, clinica);
        self.reservar(&p, clinica, &cama, e, EstadoReserva::Reservada { vence_s: ahora + self.politica.llegada_s });
        s.cama_reservada(clinica, &cama, &p.incidente);
        s.cambio(clinica);
    }
}
