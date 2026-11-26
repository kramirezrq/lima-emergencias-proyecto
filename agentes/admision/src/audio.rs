use crate::{Admision, CatalogoVias, ErrorAdmision, Extractores, Llamada};
use lima_contratos::{
    puertos::{ExtractorDeIncidente, TranscriptorDeVoz},
    Contexto,
};

impl Admision {
    /// Entrada compatible con el controlador anterior, ahora geolocalizada por defecto.
    /// Para un catálogo de vías propio y un modelo alternativo, usar recibir_audio_localizado.
    pub async fn recibir_audio<T: TranscriptorDeVoz, E: ExtractorDeIncidente>(
        &mut self,
        llamada: &Llamada,
        audio: &[u8],
        voz: &T,
        extractor: &E,
        ctx: &Contexto<'_>,
    ) -> Result<(), ErrorAdmision> {
        self.comprobar_llamada(llamada)?;
        if self.descartar_falsa(llamada) {
            return Ok(());
        }
        let catalogo = CatalogoVias::desde_mapa(ctx.mapa)?;
        let servicios = Extractores { principal: extractor, alternativa: extractor, catalogo: &catalogo };
        self.recibir_audio_localizado(llamada, audio, voz, &servicios, ctx).await
    }
}
