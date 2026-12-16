//! Cenário fictício da demo: a cidade inventada de Porto Claro.
//! Nenhum fato histórico é afirmado — é o brinquedo "e se…?" rotulado.

use crate::cenario::{Arvore, No};

fn no(id: &str, titulo: &str, pai: Option<&str>, ano: i64, p: f64, impacto: f64) -> No {
    No {
        id: id.to_string(),
        titulo: titulo.to_string(),
        pai: pai.map(|s| s.to_string()),
        ano,
        plausibilidade: p,
        impacto,
        nota: String::new(),
    }
}

pub fn arvore_demo() -> Arvore {
    Arvore {
        divergencia: "1890: a cidade fictícia de Porto Claro decide eletrificar \
                      os bondes vinte anos antes do vizinho (premissa inventada)"
            .to_string(),
        nos: vec![
            no("divergencia", "Porto Claro aposta no bonde elétrico", None, 1890, 1.0, 2.0),
            no("bondes", "Primeiras linhas elétricas rodando", Some("divergencia"), 1892, 0.80, 2.0),
            no("oficinas", "Oficinas locais aprendem a manter os carros", Some("bondes"), 1900, 0.70, 2.0),
            no("escola", "Escola técnica de eletricidade abre as portas", Some("oficinas"), 1910, 0.60, 3.0),
            no("exporta", "Porto Claro exporta peças para a região", Some("oficinas"), 1912, 0.35, 3.0),
            no("tarifas", "Tarifa cara afasta o passageiro pobre", Some("bondes"), 1895, 0.50, -2.0),
            no("cavalos", "Linhas de cavalo voltam nos bairros", Some("tarifas"), 1905, 0.45, -1.0),
            no("cocheiros", "Cocheiros resistem à troca", Some("divergencia"), 1891, 0.65, -1.0),
            no("greve", "Greve dos cocheiros para a cidade", Some("cocheiros"), 1893, 0.55, -2.0),
            no("acordo", "Acordo reaproveita cocheiros como condutores", Some("greve"), 1896, 0.60, 1.0),
            no("compensacao", "Compensação paga e transição pacífica", Some("cocheiros"), 1894, 0.40, 1.0),
        ],
    }
}
