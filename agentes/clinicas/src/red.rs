//! La red de clínicas: todas las que E9 administra, con sus camas y los tiempos entre ellas.
use crate::camas::ManijaDeCamas;
use crate::error::ErrorDeClinicas;
use crate::tiempos::MatrizDeTiempos;
use lima_contratos::{ClinicaId, Libres, MapaDeLima, NodoId};

#[derive(Debug, Clone)]
pub struct ClinicaDeLaRed {
    pub id: ClinicaId,
    /// `None` si la clínica vino en la configuración pero no está en el mapa.
    pub nodo: Option<NodoId>,
    pub camas: ManijaDeCamas,
}

#[derive(Debug, Clone)]
pub struct RedDeClinicas {
    /// En el orden de carga: primero las configuradas, luego el resto del mapa.
    clinicas: Vec<ClinicaDeLaRed>,
    tiempos: MatrizDeTiempos,
}

impl RedDeClinicas {
    /// Todas las clínicas del mapa con sus camas iniciales.
    pub fn desde_mapa(mapa: &MapaDeLima) -> Result<Self, ErrorDeClinicas> {
        Self::con_camas(mapa, &[])
    }

    /// Las clínicas de `config` (con esas camas libres) primero; después las demás del mapa.
    /// Así un escenario puede fijar las camas de CLI-03 y seguir derivando a CLI-05 del mapa.
    pub fn con_camas(mapa: &MapaDeLima, config: &[(ClinicaId, Libres)]) -> Result<Self, ErrorDeClinicas> {
        let nodo_de = |id: &ClinicaId| mapa.clinicas.iter().find(|c| &c.id == id).map(|c| c.nodo);
        let mut clinicas: Vec<ClinicaDeLaRed> = config
            .iter()
            .map(|(id, libres)| ClinicaDeLaRed {
                id: id.clone(),
                nodo: nodo_de(id),
                camas: ManijaDeCamas::nueva(*libres),
            })
            .collect();
        for c in &mapa.clinicas {
            if !clinicas.iter().any(|ya| ya.id == c.id) {
                clinicas.push(ClinicaDeLaRed {
                    id: c.id.clone(),
                    nodo: Some(c.nodo),
                    camas: ManijaDeCamas::nueva(c.camas),
                });
            }
        }
        if clinicas.is_empty() {
            return Err(ErrorDeClinicas::RedVacia);
        }
        let con_nodo: Vec<(ClinicaId, NodoId)> =
            clinicas.iter().filter_map(|c| c.nodo.map(|n| (c.id.clone(), n))).collect();
        Ok(Self { clinicas, tiempos: MatrizDeTiempos::calcular(mapa, &con_nodo) })
    }

    pub fn get(&self, id: &ClinicaId) -> Result<&ClinicaDeLaRed, ErrorDeClinicas> {
        self.clinicas.iter().find(|c| &c.id == id).ok_or_else(|| ErrorDeClinicas::ClinicaDesconocida(id.clone()))
    }

    pub fn iter(&self) -> impl Iterator<Item = &ClinicaDeLaRed> {
        self.clinicas.iter()
    }

    pub fn primera(&self) -> &ClinicaDeLaRed {
        &self.clinicas[0] // nunca vacía: lo garantiza `con_camas`
    }

    /// Segundos de viaje entre dos clínicas; infinito si alguna no tiene nodo.
    pub fn tiempo(&self, de: &ClinicaId, a: &ClinicaId) -> f64 {
        if de == a {
            return 0.0;
        }
        match self.get(a).ok().and_then(|c| c.nodo) {
            Some(nodo) => self.tiempos.hasta_nodo(de, nodo),
            None => f64::INFINITY,
        }
    }

    /// Las otras clínicas, de la más cercana a la más lejana desde `origen`.
    /// Empate de tiempo: gana el `id` menor, así el orden nunca depende del azar.
    pub fn por_cercania(&self, origen: &ClinicaId) -> Vec<&ClinicaDeLaRed> {
        let mut otras: Vec<&ClinicaDeLaRed> = self.clinicas.iter().filter(|c| &c.id != origen).collect();
        otras.sort_by(|a, b| self.tiempo(origen, &a.id).total_cmp(&self.tiempo(origen, &b.id)).then(a.id.cmp(&b.id)));
        otras
    }

    /// La clínica más cercana a un nodo (por ejemplo, la última posición de una unidad).
    pub fn mas_cercana_a(&self, nodo: NodoId) -> Option<&ClinicaDeLaRed> {
        self.clinicas
            .iter()
            .map(|c| (self.tiempos.hasta_nodo(&c.id, nodo), c))
            .filter(|(t, _)| t.is_finite())
            .min_by(|(ta, a), (tb, b)| ta.total_cmp(tb).then(a.id.cmp(&b.id)))
            .map(|(_, c)| c)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn mapa() -> MapaDeLima {
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap()
    }

    #[test]
    fn carga_las_clinicas_del_mapa() {
        let red = RedDeClinicas::desde_mapa(&mapa()).unwrap();
        let ids: Vec<_> = red.iter().map(|c| c.id.0.as_str()).collect();
        assert_eq!(ids, ["CLI-03", "CLI-05"]);
        assert_eq!(red.primera().camas.libres(), Libres { uci: 1, emerg: 4, gen: 10 });
    }

    #[test]
    fn la_configuracion_cambia_las_camas_y_va_primero() {
        let config = [(ClinicaId::nuevo("CLI-05"), Libres { uci: 0, emerg: 1, gen: 0 })];
        let red = RedDeClinicas::con_camas(&mapa(), &config).unwrap();
        assert_eq!(red.primera().id.0, "CLI-05");
        assert_eq!(red.primera().camas.libres().uci, 0);
        assert_eq!(red.por_cercania(&ClinicaId::nuevo("CLI-05"))[0].id.0, "CLI-03");
    }

    #[test]
    fn mapa_sin_clinicas_es_error() {
        let mut m = mapa();
        m.clinicas.clear();
        assert_eq!(RedDeClinicas::desde_mapa(&m).err(), Some(ErrorDeClinicas::RedVacia));
    }

    #[test]
    fn la_mas_cercana_a_su_propio_nodo_es_ella_misma() {
        let m = mapa();
        let red = RedDeClinicas::desde_mapa(&m).unwrap();
        for c in &m.clinicas {
            assert_eq!(red.mas_cercana_a(c.nodo).unwrap().id, c.id);
        }
    }
}
