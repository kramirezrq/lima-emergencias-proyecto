//! Nuestro Dijkstra contra el oráculo `petgraph` (lima-adaptadores-grafo) en el mapa de Surco.
mod comun;
use agente_clinicas::MatrizDeTiempos;
use lima_adaptadores_grafo::GrafoDeLima;

#[test]
fn tiempos_entre_clinicas_iguales_al_oraculo() {
    let mut mapa = comun::mapa_surco();
    // el oráculo solo usa aristas abiertas; nosotros usamos todas (la ambulancia pasa los cierres)
    mapa.aristas.iter_mut().for_each(|a| a.abierta = true);
    let clinicas: Vec<_> = mapa.clinicas.iter().map(|c| (c.id.clone(), c.nodo)).collect();
    let nuestra = MatrizDeTiempos::calcular(&mapa, &clinicas);
    let oraculo = GrafoDeLima::desde_mapa(&mapa);
    for (de, nodo_de) in &clinicas {
        for (_, nodo_a) in &clinicas {
            let esperado = oraculo.ruta(*nodo_de, *nodo_a).expect("Surco es conexo").costo_s;
            let calculado = nuestra.hasta_nodo(de, *nodo_a);
            assert!((esperado - calculado).abs() < 1e-6, "{de}: {calculado} contra {esperado}");
        }
    }
}
