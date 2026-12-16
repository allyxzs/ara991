//! Testes de integração do ARA 991: núcleo, validação, demo, gráfico e API.

use ara991::cenario::{analise_json, relatorio, Arvore};
use ara991::exemplo::arvore_demo;
use ara991::grafico::grafico_demo_svg;
use ara991::web::{pagina, rotear};

fn perto(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() < tol
}

#[test]
fn demo_ancoras() {
    let a = arvore_demo().analisar();
    assert_eq!(a.nos.len(), 11);
    assert_eq!(a.folhas.len(), 5);
    // Escola: 1,0 × 0,80 × 0,70 × 0,60 = 0,336 — a folha campeã.
    assert_eq!(a.folhas[0].id, "escola");
    assert!(perto(a.folhas[0].acumulada, 0.336, 1e-9));
    assert_eq!(a.folhas[0].profundidade, 3);
    assert_eq!(a.folhas[0].caminho.len(), 4);
    // Exporta: 0,80 × 0,70 × 0,35 = 0,196; acordo: 0,65 × 0,55 × 0,60.
    assert!(perto(
        a.folhas.iter().find(|f| f.id == "exporta").unwrap().acumulada,
        0.196,
        1e-9
    ));
    assert!(perto(
        a.folhas.iter().find(|f| f.id == "acordo").unwrap().acumulada,
        0.2145,
        1e-9
    ));
    // Massa das folhas: 0,336+0,196+0,18+0,2145+0,26 = 1,1865 (não soma 1:
    // os ramos não são exaustivos, e o relatório diz isso).
    assert!(perto(a.massa_folhas, 1.1865, 1e-9));
    // Gargalo do caminho campeão: o elo mais fraco é a própria escola (0,60).
    assert_eq!(a.gargalo, Some(("escola".to_string(), 0.60)));
}

#[test]
fn folhas_ordenadas_da_mais_a_menos_plausivel() {
    let a = arvore_demo().analisar();
    let ids: Vec<&str> = a.folhas.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, vec!["escola", "compensacao", "acordo", "exporta", "cavalos"]);
}

#[test]
fn relatorio_rotulado_e_deterministico() {
    let r1 = relatorio(&arvore_demo());
    assert_eq!(r1, relatorio(&arvore_demo()));
    assert!(r1.contains("Simulação contrafactual rotulada"));
    assert!(r1.contains("Não afirma fato histórico"));
    assert!(r1.contains("Porto Claro"));
    assert!(r1.contains("33,6%"));
}

#[test]
fn json_de_entrada_com_acentos_e_escapes() {
    let arvore = Arvore::de_json(
        r#"{"divergencia":"premissa \"inventada\" çã","nos":[
          {"id":"r","titulo":"Raiz","pai":null,"ano":1900,"plausibilidade":1.0},
          {"id":"a","titulo":"Ramo A","pai":"r","ano":1905,"plausibilidade":0.5,"impacto":-1.5}
        ]}"#,
    )
    .unwrap();
    let a = arvore.analisar();
    assert_eq!(a.folhas.len(), 1);
    assert!(perto(a.folhas[0].acumulada, 0.5, 1e-9));
    assert!(arvore.divergencia.contains("çã"));
}

#[test]
fn validacao_rejeita_arvores_quebradas() {
    let casos = [
        // sem raiz
        r#"{"divergencia":"x","nos":[{"id":"a","titulo":"A","pai":"a","ano":1,"plausibilidade":0.5}]}"#,
        // duas raízes
        r#"{"divergencia":"x","nos":[
            {"id":"a","titulo":"A","pai":null,"ano":1,"plausibilidade":1},
            {"id":"b","titulo":"B","pai":null,"ano":2,"plausibilidade":1}]}"#,
        // pai inexistente
        r#"{"divergencia":"x","nos":[
            {"id":"a","titulo":"A","pai":null,"ano":1,"plausibilidade":1},
            {"id":"b","titulo":"B","pai":"zzz","ano":2,"plausibilidade":0.5}]}"#,
        // id duplicado
        r#"{"divergencia":"x","nos":[
            {"id":"a","titulo":"A","pai":null,"ano":1,"plausibilidade":1},
            {"id":"a","titulo":"B","pai":"a","ano":2,"plausibilidade":0.5}]}"#,
        // plausibilidade fora da faixa
        r#"{"divergencia":"x","nos":[
            {"id":"a","titulo":"A","pai":null,"ano":1,"plausibilidade":1.5}]}"#,
        // ano andando para trás
        r#"{"divergencia":"x","nos":[
            {"id":"a","titulo":"A","pai":null,"ano":1900,"plausibilidade":1},
            {"id":"b","titulo":"B","pai":"a","ano":1890,"plausibilidade":0.5}]}"#,
        // ciclo
        r#"{"divergencia":"x","nos":[
            {"id":"r","titulo":"R","pai":null,"ano":1,"plausibilidade":1},
            {"id":"a","titulo":"A","pai":"b","ano":2,"plausibilidade":0.5},
            {"id":"b","titulo":"B","pai":"a","ano":2,"plausibilidade":0.5}]}"#,
        // JSON quebrado
        "{isto nao e json",
    ];
    for caso in casos {
        assert!(Arvore::de_json(caso).is_err(), "devia rejeitar: {}", caso);
    }
}

#[test]
fn grafico_deterministico() {
    let svg = grafico_demo_svg();
    assert_eq!(svg, grafico_demo_svg());
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("33,6%"));
    assert!(svg.contains("Escola técnica"));
}

#[test]
fn api_health_demo_e_pagina() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara991\""));
    assert!(corpo.contains("\"porta\":9910"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"id\":\"escola\""));
    assert!(corpo.contains("rotulada"));

    let pagina = pagina();
    assert!(pagina.contains("Encruzilhada"));
    assert!(pagina.contains("fictícios/inventados"));
}

#[test]
fn api_analisar_post_e_erros() {
    let entrada = r#"{"divergencia":"x","nos":[
        {"id":"r","titulo":"Raiz","pai":null,"ano":2000,"plausibilidade":1},
        {"id":"a","titulo":"Ramo","pai":"r","ano":2001,"plausibilidade":0.25}]}"#;
    let (status, _, corpo) = rotear("POST", "/api/analisar", entrada);
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"acumulada\":0.250000"));

    let (status, _, _) = rotear("POST", "/api/analisar", "{quebrado");
    assert_eq!(status, "400 Bad Request");
    let (status, _, _) = rotear("GET", "/nada", "");
    assert_eq!(status, "404 Not Found");
}

#[test]
fn analise_json_escapa_texto() {
    let arvore = Arvore::de_json(
        r#"{"divergencia":"aspas \"aqui\"","nos":[
          {"id":"r","titulo":"Raiz <b>","pai":null,"ano":2000,"plausibilidade":1}]}"#,
    )
    .unwrap();
    let json = analise_json(&arvore);
    assert!(json.contains("\\\"aqui\\\""));
    assert!(json.contains("Raiz <b>"));
}
