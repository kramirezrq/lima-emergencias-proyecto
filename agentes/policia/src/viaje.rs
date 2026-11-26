//! Recorrido de una patrulla por su ruta: dónde está en cada instante y cuánto le falta.
use crate::astar::Paso;
use lima_contratos::{AristaId, NodoId};

#[derive(Debug, Clone, PartialEq)]
pub struct Posicion {
    /// Último nodo alcanzado.
    pub nodo: NodoId,
    /// Metros que faltan hasta el final del viaje, contando lo que queda del tramo en curso.
    pub restante_m: f64,
    pub llego: bool,
}

/// El tramo que la patrulla está recorriendo en un instante dado.
#[derive(Debug, Clone, PartialEq)]
pub struct TramoEnCurso {
    pub desde: NodoId,
    pub inicio_s: f64,
    pub llegada_s: f64,
    pub paso: Paso,
}

/// Nodos de la ruta con el instante de llegada a cada uno (segundos de simulación).
#[derive(Debug, Clone, PartialEq)]
pub struct Viaje {
    nodos: Vec<NodoId>,
    llegada_s: Vec<f64>,
    pasos: Vec<Paso>,
}

impl Viaje {
    /// Sale de `origen` en `salida_s` y recorre `pasos` en orden. Sin pasos, ya está en destino.
    pub fn nuevo(origen: NodoId, salida_s: f64, pasos: Vec<Paso>) -> Self {
        let (mut nodos, mut llegada_s, mut reloj) = (vec![origen], vec![salida_s], salida_s);
        for paso in &pasos {
            reloj += paso.costo_s;
            nodos.push(paso.hasta);
            llegada_s.push(reloj);
        }
        Self { nodos, llegada_s, pasos }
    }

    pub fn destino(&self) -> NodoId {
        self.nodos[self.nodos.len() - 1]
    }

    pub fn llegada_final_s(&self) -> f64 {
        self.llegada_s[self.llegada_s.len() - 1]
    }

    /// Índice del tramo en curso, o `None` si ya llegó.
    fn indice_en_curso(&self, ahora_s: f64) -> Option<usize> {
        if ahora_s >= self.llegada_final_s() {
            return None;
        }
        Some(self.llegada_s.iter().rposition(|&t| t <= ahora_s).unwrap_or(0))
    }

    pub fn en_curso(&self, ahora_s: f64) -> Option<TramoEnCurso> {
        let i = self.indice_en_curso(ahora_s)?;
        let (inicio_s, llegada_s) = (self.llegada_s[i], self.llegada_s[i + 1]);
        Some(TramoEnCurso { desde: self.nodos[i], inicio_s, llegada_s, paso: self.pasos[i].clone() })
    }

    /// Aristas que aún le falta recorrer, incluida la del tramo en curso.
    pub fn aristas_pendientes(&self, ahora_s: f64) -> Vec<AristaId> {
        let Some(i) = self.indice_en_curso(ahora_s) else { return Vec::new() };
        self.pasos[i..].iter().map(|p| p.arista).collect()
    }

    pub fn posicion(&self, ahora_s: f64) -> Posicion {
        let Some(i) = self.indice_en_curso(ahora_s) else {
            return Posicion { nodo: self.destino(), restante_m: 0.0, llego: true };
        };
        let duracion_s = self.llegada_s[i + 1] - self.llegada_s[i];
        let avance = if duracion_s > 0.0 { ((ahora_s - self.llegada_s[i]) / duracion_s).clamp(0.0, 1.0) } else { 1.0 };
        let despues: f64 = self.pasos[i + 1..].iter().map(|p| p.largo_m).sum();
        Posicion { nodo: self.nodos[i], restante_m: self.pasos[i].largo_m * (1.0 - avance) + despues, llego: false }
    }
}
