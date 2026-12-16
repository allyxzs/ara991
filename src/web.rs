//! Servidor web local (só 127.0.0.1) e a encruzilhada interativa:
//! estrada antiga de terra que se bifurca, placas de madeira para os
//! futuros alternativos. Inline, sem CDN, sem fontes externas.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::cenario::{analise_json, Arvore};
use crate::exemplo::arvore_demo;
use crate::json::escapar;

pub const PORTA_PADRAO: u16 = 9910;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn pagina() -> String {
    PAGINA.to_string()
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (
        status,
        JSON,
        format!("{{\"erro\":\"{}\"}}", escapar(msg)),
    )
}

pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", HTML, pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            format!(
                "{{\"ok\":true,\"agente\":\"ara991\",\"nome\":\"História Contrafactual\",\
\"porta\":{},\"simulacao\":true}}",
                PORTA_PADRAO
            ),
        ),
        ("GET", "/api/demo") => ("200 OK", JSON, analise_json(&arvore_demo())),
        ("POST", "/api/analisar") => {
            if corpo.len() > 64 * 1024 {
                return erro("400 Bad Request", "corpo grande demais (máx. 64 KB)");
            }
            match Arvore::de_json(corpo) {
                Ok(arvore) => ("200 OK", JSON, analise_json(&arvore)),
                Err(e) => erro("400 Bad Request", &e),
            }
        }
        _ => erro("404 Not Found", "rota desconhecida"),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 991 · História Contrafactual — encruzilhada em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    println!("Simulação rotulada: premissas fictícias, sem afirmar fato histórico.");
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nCache-Control: no-store\r\n\
Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 991 — Encruzilhada Contrafactual</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#4c3a20;
    background:#efe3c8;background-image:radial-gradient(circle at 50% -10%,#f8efdb 0,transparent 55%)}
  .estrada{max-width:1020px;margin:24px auto;padding:24px 28px 36px}
  .cabeca{text-align:center}
  .cabeca h1{margin:0;font-size:30px;letter-spacing:2px;text-transform:uppercase}
  .cabeca p{margin:6px 0 0;font-style:italic;color:#7d6540}
  .aviso{font-family:ui-monospace,Menlo,monospace;font-size:12.5px;background:#fff3cf;
    border:1px dashed #c98a2d;border-radius:4px;padding:8px 12px;margin:16px 0;text-align:center}
  .palco{display:grid;grid-template-columns:420px 1fr;gap:30px;align-items:start}
  @media(max-width:840px){.palco{grid-template-columns:1fr}}
  .placas{display:flex;flex-direction:column;gap:10px;margin-top:6px}
  .placa{background:linear-gradient(180deg,#a9763f,#8a5a2b);color:#fdf3dd;border:2px solid #5e3d18;
    border-radius:4px;padding:10px 14px;box-shadow:0 6px 12px rgba(76,58,32,.35);position:relative}
  .placa:nth-child(odd){transform:rotate(-1.2deg)} .placa:nth-child(even){transform:rotate(1deg)}
  .placa b{font-size:16px} .placa .meta{font-family:ui-monospace,monospace;font-size:12px;opacity:.9}
  .placa .barra{height:8px;background:rgba(253,243,221,.35);border-radius:4px;margin-top:6px;overflow:hidden}
  .placa .barra i{display:block;height:100%;background:#7fc7a5}
  .caderno{background:#fbf3dd;border:2px solid #b89a68;border-radius:6px;padding:18px 20px;
    box-shadow:0 10px 22px rgba(76,58,32,.25)}
  .caderno h2{margin:0 0 8px;font-size:16px;letter-spacing:2px;text-transform:uppercase}
  textarea{width:100%;min-height:190px;font-family:ui-monospace,Menlo,monospace;font-size:12.5px;
    padding:10px;border:1px solid #b89a68;border-radius:4px;background:#fffaf0;color:#4c3a20}
  button{margin-top:12px;background:#8a5a2b;color:#fdf3dd;border:2px solid #5e3d18;border-radius:6px;
    font-family:Georgia,serif;font-size:16px;letter-spacing:1px;padding:9px 22px;cursor:pointer}
  button:hover{background:#a06a34}
  .erro{color:#b03a2e;font-family:ui-monospace,monospace;font-size:13px;margin-top:10px}
  .resumo{font-family:ui-monospace,monospace;font-size:13px;margin-top:12px;line-height:1.6}
  footer{margin-top:28px;text-align:center;color:#7d6540;font-style:italic;font-size:13px}
</style>
</head>
<body>
<div class="estrada">
  <div class="cabeca">
    <h1>Encruzilhada · ARA 991</h1>
    <p>História Contrafactual — e se tivesse sido diferente? Cenários com as contas à mostra.</p>
  </div>
  <div class="aviso">⚠ Simulação rotulada: ponto de divergência e plausibilidades são
  <b>fictícios/inventados</b>. Não afirma fato histórico, não é previsão. Roda só aqui (127.0.0.1:9910).</div>

  <div class="palco">
    <div>
      <svg viewBox="0 0 420 300" width="100%" role="img" aria-label="Encruzilhada de estrada antiga de terra com placas de madeira">
        <rect width="420" height="300" fill="#e7d9b4"/>
        <circle cx="356" cy="48" r="26" fill="#e8c96a"/>
        <path d="M0 210 Q120 190 210 205 T420 195 V300 H0 Z" fill="#cdb380"/>
        <path d="M185 300 L205 205 L215 205 L245 300 Z" fill="#b08d57"/>
        <path d="M205 208 L60 150 L40 162 L196 222 Z" fill="#b08d57"/>
        <path d="M215 208 L360 142 L382 156 L224 222 Z" fill="#b08d57"/>
        <path d="M210 300 L211 212" stroke="#8a6a42" stroke-width="3" stroke-dasharray="10 9"/>
        <g stroke="#7d6540" stroke-width="2" fill="#8fae6a">
          <circle cx="52" cy="128" r="26"/><circle cx="372" cy="118" r="30"/><circle cx="330" cy="96" r="20"/>
        </g>
        <rect x="48" y="146" width="8" height="34" fill="#6b4a26"/>
        <rect x="368" y="140" width="8" height="38" fill="#6b4a26"/>
        <g>
          <rect x="204" y="150" width="9" height="72" fill="#6b4a26"/>
          <g font-family="Georgia,serif" font-size="13" fill="#fdf3dd">
            <path d="M213 156 L292 156 L304 166 L292 176 L213 176 Z" fill="#8a5a2b" stroke="#5e3d18" stroke-width="2"/>
            <text x="222" y="170">e se…? →</text>
            <path d="M204 182 L126 182 L114 192 L126 202 L204 202 Z" fill="#a9763f" stroke="#5e3d18" stroke-width="2"/>
            <text x="132" y="196">← ou então</text>
            <path d="M213 208 L278 208 L290 218 L278 228 L213 228 Z" fill="#7a4f24" stroke="#5e3d18" stroke-width="2"/>
            <text x="222" y="222">talvez →</text>
          </g>
        </g>
      </svg>
      <h2 style="letter-spacing:2px;text-transform:uppercase;font-size:15px;color:#7d6540">
        Placas da demo — futuros finais</h2>
      <div class="placas" id="placas"></div>
      <div class="resumo" id="resumo"></div>
    </div>

    <div class="caderno">
      <h2>Caderno de cenários</h2>
      <p style="margin:0 0 10px">Monte sua árvore em JSON: um ponto de divergência,
      nós com pai, ano, plausibilidade condicional (0–1, inventada por você) e
      impacto (−5 a 5). A encruzilhada multiplica a cadeia e mostra onde ela range.</p>
      <textarea id="entrada">{"divergencia": "1900: a vila fictícia de Alto do Rio ganha uma ponte de pedra (premissa inventada)", "nos": [
 {"id":"divergencia","titulo":"Ponte de pedra inaugura","pai":null,"ano":1900,"plausibilidade":1.0,"impacto":2},
 {"id":"comercio","titulo":"Comércio cruza o rio o ano todo","pai":"divergencia","ano":1905,"plausibilidade":0.75,"impacto":2},
 {"id":"feira","titulo":"Feira regional nasce na cabeceira","pai":"comercio","ano":1912,"plausibilidade":0.6,"impacto":3},
 {"id":"pedagio","titulo":"Pedágio caro espanta o tropeiro","pai":"divergencia","ano":1903,"plausibilidade":0.5,"impacto":-2},
 {"id":"balsa","titulo":"Balsa clandestina volta a operar","pai":"pedagio","ano":1908,"plausibilidade":0.45,"impacto":-1}
]}</textarea>
      <button id="analisar" type="button">Plantar placas</button>
      <div class="erro" id="erro"></div>
      <div class="resumo" id="resultado"></div>
    </div>
  </div>
  <footer>ARA 991 · família 9xx Inteligência &amp; Pesquisa · local e privado, sem rede, sem telemetria.</footer>
</div>
<script>
const $ = id => document.getElementById(id);
const pct = v => (v*100).toFixed(1).replace(".", ",") + "%";
function mostrar(d, alvoPlacas, alvoResumo){
  alvoPlacas.innerHTML = d.folhas.map((f,i) =>
    `<div class="placa"><b>${i+1}. ${f.titulo}</b>
     <div class="meta">acumulada ${pct(f.acumulada)} · impacto ${f.impacto>=0?"+":""}${f.impacto.toFixed(1).replace(".",",")} · ${f.ano}</div>
     <div class="barra"><i style="width:${Math.min(100,f.acumulada*100)}%"></i></div></div>`).join("");
  alvoResumo.textContent = "divergência: " + d.divergencia +
    " · massa das folhas " + pct(d.massa_folhas) +
    (d.gargalo ? " · gargalo do caminho campeão: " + d.gargalo.id +
      " (" + pct(d.gargalo.plausibilidade) + ")" : "");
}
fetch("/api/demo").then(r => r.json()).then(d => mostrar(d, $("placas"), $("resumo")));
$("analisar").addEventListener("click", async () => {
  $("erro").textContent = "";
  try{
    const r = await fetch("/api/analisar", {method:"POST",
      headers:{"Content-Type":"application/json"}, body: $("entrada").value});
    const d = await r.json();
    if(!r.ok){ $("erro").textContent = "erro: " + (d.erro || r.status); return; }
    mostrar(d, $("placas"), $("resultado"));
    $("resumo").textContent = "";
  }catch(e){ $("erro").textContent = "erro de rede local: " + e; }
});
</script>
</body>
</html>
"##;
