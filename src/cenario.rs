//! Núcleo do ARA 991 — História Contrafactual (encruzilhada de estrada
//! antiga). Árvore de cenários SIMULADA e rotulada: um ponto de
//! divergência fictício, consequências encadeadas com plausibilidade
//! condicional inventada por quem monta a árvore, e a plausibilidade
//! acumulada de cada caminho (produto ao longo da cadeia). Não afirma
//! fato histórico nenhum: é um brinquedo de "e se…?" com as contas à
//! mostra.

use std::collections::HashMap;

use crate::json::{analisar, escapar, Json};

pub const AVISO: &str = "⚠ Simulação contrafactual rotulada: ponto de divergência e \
plausibilidades são fictícios/inventados para o exercício. Não afirma fato histórico, \
não é previsão. Roda só nesta máquina, sem rede.";
pub const DATA_REFERENCIA: &str = "2026-12-16";

#[derive(Debug, Clone, PartialEq)]
pub struct No {
    pub id: String,
    pub titulo: String,
    pub pai: Option<String>,
    pub ano: i64,
    /// Plausibilidade condicional (0..=1) dado o pai — número inventado.
    pub plausibilidade: f64,
    /// Impacto no mundo fictício do cenário (-5..=5).
    pub impacto: f64,
    pub nota: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arvore {
    pub divergencia: String,
    pub nos: Vec<No>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NoAnalisado {
    pub id: String,
    pub titulo: String,
    pub pai: Option<String>,
    pub ano: i64,
    pub profundidade: usize,
    pub plausibilidade: f64,
    pub acumulada: f64,
    pub impacto: f64,
    pub folha: bool,
    pub caminho: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub divergencia: String,
    pub nos: Vec<NoAnalisado>,
    /// Folhas ordenadas da mais para a menos plausível (acumulada).
    pub folhas: Vec<NoAnalisado>,
    pub massa_folhas: f64,
    pub gargalo: Option<(String, f64)>,
}

impl Arvore {
    pub fn de_json(texto: &str) -> Result<Arvore, String> {
        let raiz = analisar(texto)?;
        let divergencia = raiz
            .campo("divergencia")
            .and_then(Json::texto)
            .ok_or("campo 'divergencia' (texto) é obrigatório")?
            .to_string();
        let lista = raiz
            .campo("nos")
            .and_then(Json::lista)
            .ok_or("campo 'nos' (lista) é obrigatório")?;
        let mut nos = Vec::new();
        for item in lista {
            let id = item
                .campo("id")
                .and_then(Json::texto)
                .ok_or("cada nó precisa de 'id' (texto)")?
                .to_string();
            let titulo = item
                .campo("titulo")
                .and_then(Json::texto)
                .ok_or("cada nó precisa de 'titulo' (texto)")?
                .to_string();
            let pai = match item.campo("pai") {
                None | Some(Json::Nulo) => None,
                Some(v) => Some(
                    v.texto()
                        .ok_or("'pai' precisa ser texto ou null")?
                        .to_string(),
                ),
            };
            let ano = item
                .campo("ano")
                .and_then(Json::numero)
                .ok_or("cada nó precisa de 'ano' (número)")? as i64;
            let plausibilidade = item
                .campo("plausibilidade")
                .and_then(Json::numero)
                .ok_or("cada nó precisa de 'plausibilidade' (0..1)")?;
            let impacto = item
                .campo("impacto")
                .and_then(Json::numero)
                .unwrap_or(0.0);
            let nota = item
                .campo("nota")
                .and_then(Json::texto)
                .unwrap_or("")
                .to_string();
            nos.push(No {
                id,
                titulo,
                pai,
                ano,
                plausibilidade,
                impacto,
                nota,
            });
        }
        let arvore = Arvore { divergencia, nos };
        arvore.validar()?;
        Ok(arvore)
    }

    pub fn validar(&self) -> Result<(), String> {
        if self.nos.is_empty() {
            return Err("árvore sem nós".to_string());
        }
        if self.nos.len() > 200 {
            return Err("árvore grande demais para o brinquedo (máx. 200 nós)".to_string());
        }
        let mut ids: HashMap<&str, &No> = HashMap::new();
        for no in &self.nos {
            if no.id.trim().is_empty() || no.titulo.trim().is_empty() {
                return Err("nó com id ou título vazio".to_string());
            }
            if ids.insert(no.id.as_str(), no).is_some() {
                return Err(format!("id duplicado: '{}'", no.id));
            }
            if !(0.0..=1.0).contains(&no.plausibilidade) {
                return Err(format!(
                    "plausibilidade fora de 0..1 no nó '{}': {}",
                    no.id, no.plausibilidade
                ));
            }
            if !(-5.0..=5.0).contains(&no.impacto) {
                return Err(format!(
                    "impacto fora de -5..5 no nó '{}': {}",
                    no.id, no.impacto
                ));
            }
        }
        let raizes: Vec<&No> = self.nos.iter().filter(|n| n.pai.is_none()).collect();
        if raizes.len() != 1 {
            return Err(format!(
                "esperava exatamente 1 raiz (o ponto de divergência), achei {}",
                raizes.len()
            ));
        }
        for no in &self.nos {
            if let Some(pai) = &no.pai {
                if !ids.contains_key(pai.as_str()) {
                    return Err(format!("pai inexistente '{}' do nó '{}'", pai, no.id));
                }
            }
            // Sobe até a raiz detectando ciclo e ano que anda para trás.
            let mut atual = no;
            let mut vistos = vec![atual.id.as_str()];
            while let Some(pai_id) = &atual.pai {
                let pai = ids[pai_id.as_str()];
                if vistos.contains(&pai.id.as_str()) {
                    return Err(format!("ciclo na árvore envolvendo '{}'", pai.id));
                }
                if atual.ano < pai.ano {
                    return Err(format!(
                        "ano anda para trás: '{}' ({}) antes do pai '{}' ({})",
                        atual.id, atual.ano, pai.id, pai.ano
                    ));
                }
                vistos.push(pai.id.as_str());
                atual = pai;
            }
        }
        Ok(())
    }

    pub fn analisar(&self) -> Analise {
        let por_id: HashMap<&str, &No> =
            self.nos.iter().map(|n| (n.id.as_str(), n)).collect();
        let tem_filho: std::collections::HashSet<&str> = self
            .nos
            .iter()
            .filter_map(|n| n.pai.as_deref())
            .collect();
        let mut analisados: Vec<NoAnalisado> = Vec::new();
        for no in &self.nos {
            let mut caminho = vec![no.titulo.clone()];
            let mut acumulada = no.plausibilidade;
            let mut profundidade = 0usize;
            let mut atual = no;
            while let Some(pai_id) = &atual.pai {
                let pai = por_id[pai_id.as_str()];
                caminho.push(pai.titulo.clone());
                acumulada *= pai.plausibilidade;
                profundidade += 1;
                atual = pai;
            }
            caminho.reverse();
            analisados.push(NoAnalisado {
                id: no.id.clone(),
                titulo: no.titulo.clone(),
                pai: no.pai.clone(),
                ano: no.ano,
                profundidade,
                plausibilidade: no.plausibilidade,
                acumulada,
                impacto: no.impacto,
                folha: !tem_filho.contains(no.id.as_str()),
                caminho,
            });
        }
        let mut folhas: Vec<NoAnalisado> =
            analisados.iter().filter(|n| n.folha).cloned().collect();
        folhas.sort_by(|a, b| {
            b.acumulada
                .partial_cmp(&a.acumulada)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.id.cmp(&b.id))
        });
        let massa_folhas: f64 = folhas.iter().map(|f| f.acumulada).sum();
        // Gargalo: elo condicional mais fraco no caminho da folha campeã.
        let gargalo = folhas.first().and_then(|campea| {
            let mut elos: Vec<(&str, f64)> = Vec::new();
            let mut atual = por_id[campea.id.as_str()];
            loop {
                elos.push((atual.id.as_str(), atual.plausibilidade));
                match &atual.pai {
                    Some(pai_id) => atual = por_id[pai_id.as_str()],
                    None => break,
                }
            }
            elos.into_iter()
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(id, p)| (id.to_string(), p))
        });
        Analise {
            divergencia: self.divergencia.clone(),
            nos: analisados,
            folhas,
            massa_folhas,
            gargalo,
        }
    }
}

pub fn fmt_impacto(v: f64) -> String {
    format!("{:+.1}", v).replace('.', ",")
}

pub fn fmt_pct(v: f64) -> String {
    format!("{:.1}%", v * 100.0).replace('.', ",")
}

pub fn relatorio(arvore: &Arvore) -> String {
    let a = arvore.analisar();
    let mut s = String::new();
    s.push_str("ARA 991 — História Contrafactual (encruzilhada de estrada antiga)\n");
    s.push_str(AVISO);
    s.push_str(&format!(
        "\n\ndivergencia: {}\n{} nós, {} futuros finais (folhas), massa das folhas: {}\n",
        a.divergencia,
        a.nos.len(),
        a.folhas.len(),
        fmt_pct(a.massa_folhas)
    ));
    s.push_str("\nárvore (plausibilidade condicional → acumulada):\n");
    let mut ordenados = a.nos.clone();
    ordenados.sort_by(|x, y| {
        x.profundidade
            .cmp(&y.profundidade)
            .then_with(|| x.ano.cmp(&y.ano))
            .then_with(|| x.id.cmp(&y.id))
    });
    for no in &ordenados {
        s.push_str(&format!(
            "{}[{}] {} ({}) {} → {} impacto {}\n",
            "  ".repeat(no.profundidade),
            no.id,
            no.titulo,
            no.ano,
            fmt_pct(no.plausibilidade),
            fmt_pct(no.acumulada),
            fmt_impacto(no.impacto)
        ));
    }
    s.push_str("\nfuturos finais, do mais ao menos plausível:\n");
    for (i, folha) in a.folhas.iter().enumerate() {
        s.push_str(&format!(
            "  {}. [{}] {} — acumulada {} (impacto {})\n     caminho: {}\n",
            i + 1,
            folha.id,
            folha.titulo,
            fmt_pct(folha.acumulada),
            fmt_impacto(folha.impacto),
            folha.caminho.join(" → ")
        ));
    }
    if let Some((id, p)) = &a.gargalo {
        s.push_str(&format!(
            "\ngargalo do caminho campeão: elo '{}' com {} — é ali que o cenário range.\n",
            id,
            fmt_pct(*p)
        ));
    }
    s.push_str(
        "\nLeitura honesta: a massa das folhas não precisa somar 100% — os ramos \
não são exaustivos nem os números vêm de dados; são plausibilidades inventadas \
para enxergar onde a cadeia de \"e se\" fica fina.\n",
    );
    s
}

pub fn analise_json(arvore: &Arvore) -> String {
    let a = arvore.analisar();
    let no_json = |n: &NoAnalisado| -> String {
        let caminho: Vec<String> = n
            .caminho
            .iter()
            .map(|t| format!("\"{}\"", escapar(t)))
            .collect();
        format!(
            "{{\"id\":\"{}\",\"titulo\":\"{}\",\"pai\":{},\"ano\":{},\
\"profundidade\":{},\"plausibilidade\":{:.4},\"acumulada\":{:.6},\
\"impacto\":{:.2},\"folha\":{},\"caminho\":[{}]}}",
            escapar(&n.id),
            escapar(&n.titulo),
            n.pai
                .as_ref()
                .map(|p| format!("\"{}\"", escapar(p)))
                .unwrap_or_else(|| "null".to_string()),
            n.ano,
            n.profundidade,
            n.plausibilidade,
            n.acumulada,
            n.impacto,
            n.folha,
            caminho.join(",")
        )
    };
    let nos: Vec<String> = a.nos.iter().map(no_json).collect();
    let folhas: Vec<String> = a.folhas.iter().map(no_json).collect();
    let gargalo = match &a.gargalo {
        Some((id, p)) => format!("{{\"id\":\"{}\",\"plausibilidade\":{:.4}}}", escapar(id), p),
        None => "null".to_string(),
    };
    format!(
        "{{\"aviso\":\"{}\",\"data_referencia\":\"{}\",\"divergencia\":\"{}\",\
\"nos\":[{}],\"folhas\":[{}],\"massa_folhas\":{:.6},\"gargalo\":{}}}",
        escapar(AVISO),
        DATA_REFERENCIA,
        escapar(&a.divergencia),
        nos.join(","),
        folhas.join(","),
        a.massa_folhas,
        gargalo
    )
}
