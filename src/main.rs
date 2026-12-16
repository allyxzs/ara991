//! CLI do ARA 991 · História Contrafactual: demo, analisar, grafico,
//! serve, --version/--help.

use std::process::ExitCode;

use ara991::cenario::{relatorio, Arvore};
use ara991::exemplo::arvore_demo;
use ara991::grafico::grafico_demo_svg;
use ara991::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara991 1.0.0";

const AJUDA: &str = "\
ARA 991 · História Contrafactual — encruzilhada de estrada antiga
E se tivesse sido diferente? Árvore de cenários simulada e rotulada:
ponto de divergência fictício, consequências encadeadas e a
plausibilidade acumulada de cada futuro. Não afirma fato histórico.

Uso:
  ara991 demo                    cenário fictício de Porto Claro (1890)
  ara991 analisar arquivo.json   analisa a sua árvore de cenários
  ara991 grafico [saida.svg]     árvore da demo em SVG (padrão: stdout)
  ara991 serve [--porta N]       encruzilhada web em http://127.0.0.1:9910/
  ara991 --version               versão
  ara991 --help                  esta ajuda

Formato do arquivo (veja exemplo/cenario.json):
  {\"divergencia\": \"premissa inventada\", \"nos\": [
    {\"id\":\"divergencia\",\"titulo\":\"...\",\"pai\":null,\"ano\":1890,
     \"plausibilidade\":1.0,\"impacto\":2},
    {\"id\":\"ramo\",\"titulo\":\"...\",\"pai\":\"divergencia\",\"ano\":1895,
     \"plausibilidade\":0.7,\"impacto\":1}]}

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto: &[String] = if args.is_empty() { &[] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio(&arvore_demo()));
            ExitCode::SUCCESS
        }
        "analisar" => {
            let Some(caminho) = resto.first() else {
                return erro("uso: analisar arquivo.json");
            };
            let texto = match std::fs::read_to_string(caminho) {
                Ok(t) => t,
                Err(e) => return erro(&format!("não consegui ler '{}': {}", caminho, e)),
            };
            match Arvore::de_json(&texto) {
                Ok(arvore) => {
                    print!("{}", relatorio(&arvore));
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "grafico" => {
            let svg = grafico_demo_svg();
            match resto.first() {
                None => {
                    print!("{}", svg);
                    ExitCode::SUCCESS
                }
                Some(caminho) => match std::fs::write(caminho, svg) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => erro(&format!("não consegui escrever '{}': {}", caminho, e)),
                },
            }
        }
        "serve" => {
            let mut porta = PORTA_PADRAO;
            let mut i = 0;
            while i < resto.len() {
                match resto[i].as_str() {
                    "--porta" => {
                        i += 1;
                        match resto.get(i).and_then(|v| v.parse::<u16>().ok()) {
                            Some(p) => porta = p,
                            None => return erro("--porta precisa de um número válido"),
                        }
                    }
                    outro => {
                        return erro(&format!("argumento desconhecido: {}", outro));
                    }
                }
                i += 1;
            }
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("servidor: {}", e)),
            }
        }
        outro => erro(&format!("comando desconhecido: {} (tente --help)", outro)),
    }
}
