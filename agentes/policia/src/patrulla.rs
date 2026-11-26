//! Una patrulla: su misión, su viaje y qué hace cuando cambian las calles.
use crate::astar::{ruta_minima, Recorrido};
use crate::calles::GrafoDeCalles;
use crate::desvio::Ancla;
use crate::error::ErrorDeRuta;
use crate::transito::Transito;
use crate::viaje::{Posicion, Viaje};
use lima_contratos::{AristaId, Evento, IncidenteId, NodoId, UnidadId};

#[derive(Debug, Clone, PartialEq)]
pub struct Mision {
    pub incidente: IncidenteId,
    pub destino: NodoId,
}

pub struct Patrulla {
    unidad: UnidadId,
    nodo: NodoId,
    mision: Option<Mision>,
    viaje: Option<Viaje>,
    sin_acceso: bool,
    /// Metros que faltarían por la ruta habitual si el destino no estuviera aislado.
    falta_estimada_m: f64,
    averia_programada: Option<(f64, String)>,
    averiada: bool,
    /// Reporte tal como era antes del primer cambio de un instante: (instante, nodo, restante).
    reporte_previo: Option<(f64, NodoId, f64)>,
}

impl Patrulla {
    pub fn nueva(unidad: UnidadId, nodo: NodoId) -> Self {
        let (mision, viaje, averia_programada, reporte_previo) = (None, None, None, None);
        let (sin_acceso, falta_estimada_m, averiada) = (false, 0.0, false);
        Self { unidad, nodo, mision, viaje, sin_acceso, falta_estimada_m, averia_programada, averiada, reporte_previo }
    }

    pub fn programar_averia(&mut self, en_s: f64, causa: &str) {
        self.averia_programada = Some((en_s, causa.to_string()));
    }

    pub fn nodo(&self) -> NodoId {
        self.nodo
    }

    pub fn mision(&self) -> Option<&Mision> {
        self.mision.as_ref()
    }

    /// Tiene misión pero hoy no existe camino abierto hasta el destino.
    pub fn sin_acceso(&self) -> bool {
        self.sin_acceso
    }

    pub fn averiada(&self) -> bool {
        self.averiada
    }

    /// Aristas que aún le falta recorrer (ninguna debe estar cerrada).
    pub fn aristas_pendientes(&self, ahora_s: f64) -> Vec<AristaId> {
        self.viaje.as_ref().map(|v| v.aristas_pendientes(ahora_s)).unwrap_or_default()
    }

    fn posicion(&self, ahora_s: f64) -> Posicion {
        let quieta = Posicion { nodo: self.nodo, restante_m: 0.0, llego: false };
        self.viaje.as_ref().map_or(quieta, |v| v.posicion(ahora_s))
    }

    /// Nodo y metros restantes que reportaría ahora mismo.
    fn reporte(&self, ahora_s: f64) -> (NodoId, f64) {
        let posicion = self.posicion(ahora_s);
        let pendiente = if self.sin_acceso { self.falta_estimada_m } else { 0.0 };
        (posicion.nodo, if self.averiada { 0.0 } else { posicion.restante_m + pendiente })
    }

    /// Lo que cambia en un instante se reporta desde el tick siguiente. Así el `UnidadEn` de ese
    /// instante es el mismo llegue el evento antes del tick (ejecutor tokio) o después (simulador).
    fn conservar_reporte(&mut self, ahora_s: f64) {
        if self.reporte_previo.is_none_or(|(t, ..)| t != ahora_s) {
            let (nodo, restante_m) = self.reporte(ahora_s);
            self.reporte_previo = Some((ahora_s, nodo, restante_m));
        }
    }

    /// Si va por una calle abierta, termina ese tramo y se desvía en el nodo siguiente. Si la
    /// calle que recorre acaba de cerrarse, vuelve al nodo del que salió (simplificación).
    fn ancla(&self, ahora_s: f64, transito: &Transito) -> Ancla {
        let Some(tramo) = self.viaje.as_ref().and_then(|v| v.en_curso(ahora_s)) else {
            return Ancla { nodo: self.posicion(ahora_s).nodo, salida_s: ahora_s, en_curso: None };
        };
        if transito.esta_cerrada(tramo.paso.arista) {
            return Ancla { nodo: tramo.desde, salida_s: ahora_s, en_curso: None };
        }
        let en_curso = Some((tramo.desde, tramo.inicio_s, tramo.paso.clone()));
        Ancla { nodo: tramo.paso.hasta, salida_s: tramo.llegada_s, en_curso }
    }

    fn candidato(
        &self,
        destino: NodoId,
        ahora_s: f64,
        g: &GrafoDeCalles,
        t: &Transito,
    ) -> (Ancla, Result<Recorrido, ErrorDeRuta>) {
        let ancla = self.ancla(ahora_s, t);
        let recorrido = ruta_minima(g, |tramo| t.costo_policial(tramo), ancla.nodo, destino);
        (ancla, recorrido)
    }

    pub fn asignar(&mut self, mision: Mision, ahora_s: f64, grafo: &GrafoDeCalles, transito: &Transito) {
        if self.averiada {
            tracing::warn!(unidad = %self.unidad, "asignación ignorada: la patrulla está averiada");
            return;
        }
        if self.mision.as_ref() == Some(&mision) {
            return; // asignación repetida: sigue con la ruta que ya tiene
        }
        let (incidente, destino) = (&mision.incidente, mision.destino.0);
        tracing::info!(t = ahora_s, unidad = %self.unidad, %incidente, destino, "recibe UnidadAsignada");
        self.conservar_reporte(ahora_s);
        self.mision = Some(mision);
        self.planificar(ahora_s, grafo, transito);
    }

    /// Calcula la ruta a la misión con el estado vigente de las calles.
    pub fn planificar(&mut self, ahora_s: f64, grafo: &GrafoDeCalles, transito: &Transito) {
        let Some(destino) = self.mision.as_ref().map(|m| m.destino) else { return };
        self.conservar_reporte(ahora_s);
        let (ancla, recorrido) = self.candidato(destino, ahora_s, grafo, transito);
        self.sin_acceso = false;
        match recorrido {
            Ok(r) => {
                let nodos: Vec<u32> = r.ruta.nodos.iter().map(|n| n.0).collect();
                let aristas: Vec<u32> = r.pasos.iter().map(|p| p.arista.0).collect();
                let (costo_s, expandidos) = (r.ruta.costo_s, r.expandidos);
                tracing::info!(t = ahora_s, unidad = %self.unidad, ?nodos, ?aristas, costo_s, expandidos, "ruta calculada con A*");
                self.viaje = Some(ancla.viaje(r.pasos));
            }
            Err(ErrorDeRuta::SinCamino(de, a)) => {
                tracing::warn!(t = ahora_s, unidad = %self.unidad, de, a, "destino inalcanzable: espera una reapertura");
                self.sin_acceso = true;
                let libre = ruta_minima(grafo, |tramo| transito.costo_sin_cierres(tramo), ancla.nodo, destino);
                self.falta_estimada_m = libre.map_or(0.0, |r| r.pasos.iter().map(|p| p.largo_m).sum());
                self.viaje = Some(ancla.viaje(Vec::new()));
            }
            Err(error) => {
                tracing::warn!(unidad = %self.unidad, %error, "misión descartada");
                self.mision = None;
                self.viaje = Some(ancla.viaje(Vec::new()));
            }
        }
    }

    /// Tras un cierre o una reapertura: se desvía si su ruta quedó cortada o no tenía acceso, y
    /// cambia de ruta si ahora existe una que llega antes.
    pub fn al_cambiar_calles(&mut self, ahora_s: f64, grafo: &GrafoDeCalles, transito: &Transito) {
        let Some(destino) = self.mision.as_ref().map(|m| m.destino) else { return };
        let cortada = self.aristas_pendientes(ahora_s).iter().any(|a| transito.esta_cerrada(*a));
        if cortada || self.sin_acceso {
            return self.planificar(ahora_s, grafo, transito);
        }
        let Some(llegada_actual_s) = self.viaje.as_ref().map(Viaje::llegada_final_s) else { return };
        let (ancla, Ok(recorrido)) = self.candidato(destino, ahora_s, grafo, transito) else { return };
        let mejor = ancla.viaje(recorrido.pasos);
        if mejor.llegada_final_s() + 1e-6 < llegada_actual_s {
            self.conservar_reporte(ahora_s);
            tracing::info!(t = ahora_s, unidad = %self.unidad, llegada_s = mejor.llegada_final_s(), "cambia a una ruta más rápida");
            self.viaje = Some(mejor);
        }
    }

    /// Avanza hasta `ahora_s` y reporta la posición; si toca, declara la avería programada.
    pub fn al_tick(&mut self, ahora_s: f64) -> Vec<Evento> {
        let posicion = self.posicion(ahora_s);
        self.nodo = posicion.nodo;
        let mut eventos = Vec::new();
        if let Some((_, causa)) = self.averia_programada.take_if(|(en_s, _)| ahora_s >= *en_s) {
            tracing::warn!(t = ahora_s, unidad = %self.unidad, nodo = self.nodo.0, causa, "patrulla averiada: publica UnidadAveriada");
            (self.viaje, self.mision, self.sin_acceso, self.averiada) = (None, None, false, true);
            eventos.push(Evento::UnidadAveriada { unidad: self.unidad.clone(), causa });
        } else if posicion.llego {
            self.viaje = None;
            if !self.sin_acceso && self.mision.take().is_some() {
                tracing::info!(unidad = %self.unidad, nodo = self.nodo.0, t = ahora_s, "patrulla llegó al incidente");
            }
        }
        let (nodo, restante_m) = match self.reporte_previo.take() {
            Some((t, nodo, restante_m)) if t == ahora_s => (nodo, restante_m),
            _ => self.reporte(ahora_s),
        };
        tracing::debug!(t = ahora_s, unidad = %self.unidad, nodo = nodo.0, restante_m, "publica UnidadEn");
        eventos.push(Evento::UnidadEn { unidad: self.unidad.clone(), nodo, restante_m });
        eventos
    }
}
