//! Red simulada entre réplicas: caídas y particiones. Un sobre tarda un paso en llegar.
use crate::rpc::Sobre;

#[derive(Debug, Clone)]
pub struct Red {
    caidas: Vec<bool>,
    /// Grupo de cada réplica; dos réplicas se ven solo si están en el mismo grupo.
    grupo: Vec<usize>,
    en_vuelo: Vec<Sobre>,
}

impl Red {
    pub fn nueva(total: usize) -> Self {
        Self {
            caidas: vec![false; total],
            grupo: vec![0; total],
            en_vuelo: Vec::new(),
        }
    }

    pub fn viva(&self, id: usize) -> bool {
        !self.caidas.get(id).copied().unwrap_or(true)
    }

    pub fn tumbar(&mut self, id: usize) {
        self.caidas[id] = true;
    }

    pub fn levantar(&mut self, id: usize) {
        self.caidas[id] = false;
    }

    /// Separa la red; las réplicas que no aparecen en `grupos` quedan solas.
    pub fn particionar(&mut self, grupos: &[Vec<usize>]) {
        let total = self.grupo.len();
        self.grupo = (0..total).map(|id| grupos.len() + id).collect();
        for (g, miembros) in grupos.iter().enumerate() {
            miembros
                .iter()
                .filter(|id| **id < total)
                .for_each(|id| self.grupo[*id] = g);
        }
    }

    pub fn sanar(&mut self) {
        self.grupo.iter_mut().for_each(|g| *g = 0);
    }

    pub fn conectadas(&self, a: usize, b: usize) -> bool {
        self.viva(a) && self.viva(b) && self.grupo[a] == self.grupo[b]
    }

    pub fn enviar(&mut self, sobres: Vec<Sobre>) {
        self.en_vuelo.extend(sobres);
    }

    /// Saca los sobres que llegan en este paso; los que cruzan una partición se pierden.
    pub fn entregar(&mut self) -> Vec<Sobre> {
        let sobres = std::mem::take(&mut self.en_vuelo);
        sobres
            .into_iter()
            .filter(|s| self.conectadas(s.de, s.para))
            .collect()
    }
}
