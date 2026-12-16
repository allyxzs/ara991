//! Gráfico SVG determinístico: a árvore de cenários desenhada como
//! encruzilhada — profundidade no eixo x, folhas empilhadas no y,
//! espessura do galho proporcional à plausibilidade acumulada.

use std::collections::HashMap;

use crate::cenario::{fmt_pct, Arvore};
use crate::exemplo::arvore_demo;

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg(arvore: &Arvore) -> String {
    let analise = arvore.analisar();
    let por_id: HashMap<&str, usize> = analise
        .nos
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    let mut filhos: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut raiz = "";
    for no in &analise.nos {
        match &no.pai {
            Some(pai) => filhos.entry(pai.as_str()).or_default().push(no.id.as_str()),
            None => raiz = no.id.as_str(),
        }
    }
    // y de cada nó: folhas em ordem DFS, internos na média dos filhos.
    let mut y_de: HashMap<&str, f64> = HashMap::new();
    let mut proxima_folha = 0usize;
    fn posicionar<'a>(
        id: &'a str,
        filhos: &HashMap<&'a str, Vec<&'a str>>,
        y_de: &mut HashMap<&'a str, f64>,
        proxima: &mut usize,
    ) -> f64 {
        match filhos.get(id) {
            None => {
                let y = *proxima as f64;
                *proxima += 1;
                y_de.insert(id, y);
                y
            }
            Some(lista) => {
                let ys: Vec<f64> = lista
                    .iter()
                    .map(|f| posicionar(f, filhos, y_de, proxima))
                    .collect();
                let y = ys.iter().sum::<f64>() / ys.len() as f64;
                y_de.insert(id, y);
                y
            }
        }
    }
    posicionar(raiz, &filhos, &mut y_de, &mut proxima_folha);
    let folhas = proxima_folha.max(1);
    let profundidade_max = analise
        .nos
        .iter()
        .map(|n| n.profundidade)
        .max()
        .unwrap_or(0)
        .max(1);
    let (largura, altura) = (820.0, 460.0);
    let (x0, x1, y0, y1) = (70.0, 470.0, 110.0, 400.0);
    let px = |prof: usize| x0 + (x1 - x0) * prof as f64 / profundidade_max as f64;
    let py = |id: &str| {
        if folhas == 1 {
            (y0 + y1) / 2.0
        } else {
            y0 + (y1 - y0) * y_de[id] / (folhas - 1) as f64
        }
    };
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" \
viewBox=\"0 0 {} {}\">\n",
        largura, altura, largura, altura
    ));
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#efe3c8\"/>\n");
    s.push_str(
        "<text x=\"32\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"24\" \
fill=\"#4c3a20\">ARA 991 · História Contrafactual — árvore da demo</text>\n",
    );
    s.push_str(
        "<text x=\"32\" y=\"68\" font-family=\"Georgia,serif\" font-size=\"14\" \
font-style=\"italic\" fill=\"#7d6540\">simulação rotulada: plausibilidade acumulada \
de cada futuro, premissas inventadas</text>\n",
    );
    for no in &analise.nos {
        if let Some(pai) = &no.pai {
            let pai_no = &analise.nos[por_id[pai.as_str()]];
            let espessura = 1.0 + 7.0 * no.acumulada;
            s.push_str(&format!(
                "<path d=\"M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}\" \
fill=\"none\" stroke=\"#8a6a42\" stroke-width=\"{:.1}\" opacity=\"0.75\"/>\n",
                px(pai_no.profundidade),
                py(pai),
                px(pai_no.profundidade) + 40.0,
                py(pai),
                px(no.profundidade) - 40.0,
                py(&no.id),
                px(no.profundidade),
                py(&no.id),
                espessura
            ));
        }
    }
    for no in &analise.nos {
        let cor = if no.folha { "#2e6f5e" } else { "#8a5a2b" };
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{}\" fill=\"{}\" stroke=\"#4c3a20\" \
stroke-width=\"1.5\"/>\n",
            px(no.profundidade),
            py(&no.id),
            if no.folha { 7 } else { 6 },
            cor
        ));
        let rotulo = if no.folha {
            format!("{} · {}", no.titulo, fmt_pct(no.acumulada))
        } else {
            no.id.clone()
        };
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" \
fill=\"#4c3a20\">{}</text>\n",
            px(no.profundidade) + 12.0,
            py(&no.id) + 4.0,
            escapar_xml(&rotulo)
        ));
    }
    s.push_str(
        "<text x=\"32\" y=\"438\" font-family=\"Georgia,serif\" font-size=\"13\" \
fill=\"#7d6540\">Galhos grossos = cadeia mais plausível dentro do brinquedo; \
não é fato nem previsão.</text>\n</svg>\n",
    );
    s
}

pub fn grafico_demo_svg() -> String {
    grafico_svg(&arvore_demo())
}
