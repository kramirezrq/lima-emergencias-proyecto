use lima_contratos::{Agente, AgenteId, Contexto, Evento, Mensaje, NodoId, UnidadId};

/// Hace de E1 a E4 para probar a E10: publica `UnidadEn` en cada tick, salvo en una ventana de silencio.
pub struct UnidadFalsa {
    id: UnidadId,
    nodo: NodoId,
    silencio: Option<(f64, f64)>,
}

impl UnidadFalsa {
    pub fn nueva(id: &str, nodo: u32) -> Self {
        Self { id: UnidadId::nuevo(id), nodo: NodoId(nodo), silencio: None }
    }

    /// No reporta posición desde `desde_s` hasta `hasta_s` (por ejemplo, un túnel).
    pub fn calla_entre(mut self, desde_s: f64, hasta_s: f64) -> Self {
        self.silencio = Some((desde_s, hasta_s));
        self
    }
}

impl Agente for UnidadFalsa {
    fn id(&self) -> AgenteId { AgenteId::nuevo(&format!("unidad-falsa-{}", self.id)) }

    fn escucha(&self, _evento: &Evento) -> bool { false }

    fn manejar(&mut self, _entrada: &Mensaje, _ctx: &Contexto) -> Vec<Evento> { Vec::new() }

    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        if self.silencio.is_some_and(|(desde, hasta)| ctx.ahora_s >= desde && ctx.ahora_s < hasta) { return Vec::new(); }
        vec![Evento::UnidadEn { unidad: self.id.clone(), nodo: self.nodo, restante_m: 0.0 }]
    }
}
