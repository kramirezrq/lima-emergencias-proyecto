use crate::{validacion, Admision, CatalogoVias, ErrorAdmision, Llamada};
use lima_contratos::{
    puertos::{ExtractorDeIncidente, TranscriptorDeVoz},
    Contexto, Evento,
};

/// Principal y alternativa, con un presupuesto total de tres solicitudes.
/// El primer rechazo (incluida semántica/ubicación) cambia a la alternativa.
pub struct Extractores<'a, P, A> {
    pub principal: &'a P,
    pub alternativa: &'a A,
    pub catalogo: &'a CatalogoVias,
}

impl Admision {
    /// Entrada de texto ya transcrito. El LLM no decide el ID, el distrito ni la ubicación.
    pub async fn recibir_texto_localizado<P: ExtractorDeIncidente, A: ExtractorDeIncidente>(
        &mut self,
        llamada: &Llamada,
        texto: &str,
        servicios: &Extractores<'_, P, A>,
        ctx: &Contexto<'_>,
    ) -> Result<(), ErrorAdmision> {
        self.comprobar_llamada(llamada)?;
        if self.descartar_falsa(llamada) {
            return Ok(());
        }
        if texto.trim().is_empty() || texto.len() > 8192 {
            return self.pedir_repetir(ErrorAdmision::Transcripcion);
        }
        for intento in 0..3 {
            let respuesta = if intento == 0 {
                servicios.principal.extraer(texto).await
            } else {
                servicios.alternativa.extraer(texto).await
            };
            let Ok(mut borrador) = respuesta else {
                continue;
            };
            let Ok(nodo) =
                servicios.catalogo.resolver(&borrador.via, &llamada.distrito, borrador.nodo, ctx.mapa)
            else {
                continue;
            };
            borrador.nodo = Some(nodo);
            let Ok(incidente) = validacion::incidente(llamada, borrador, ctx) else {
                continue;
            };
            self.terminadas.insert(llamada.id.clone());
            self.pendientes.push_back(Evento::IncidenteReportado { incidente });
            return Ok(());
        }
        self.pedir_repetir(ErrorAdmision::Reintentos)
    }
    /// Ruta de voz con el mismo filtro, geolocalización y validación que la entrada de texto.
    /// La llamada remota se realiza fuera del bucle del simulador.
    pub async fn recibir_audio_localizado<
        T: TranscriptorDeVoz,
        P: ExtractorDeIncidente,
        A: ExtractorDeIncidente,
    >(
        &mut self,
        llamada: &Llamada,
        audio: &[u8],
        voz: &T,
        servicios: &Extractores<'_, P, A>,
        ctx: &Contexto<'_>,
    ) -> Result<(), ErrorAdmision> {
        self.comprobar_llamada(llamada)?;
        if self.descartar_falsa(llamada) {
            return Ok(());
        }
        if !crate::wav::valido(audio) {
            return self.pedir_repetir(ErrorAdmision::Audio);
        }
        let texto = match voz.transcribir(audio).await {
            Ok(t) if !t.trim().is_empty() && t.len() <= 8192 => t,
            _ => return self.pedir_repetir(ErrorAdmision::Transcripcion),
        };
        self.recibir_texto_localizado(llamada, &texto, servicios, ctx).await
    }
}
