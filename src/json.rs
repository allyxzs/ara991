//! JSON mínimo (só stdlib): parser recursivo para a entrada e escape
//! para a saída. Sem crates externas.

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(Vec<(String, Json)>),
}

impl Json {
    pub fn campo(&self, nome: &str) -> Option<&Json> {
        match self {
            Json::Objeto(pares) => pares.iter().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Json::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Json]> {
        match self {
            Json::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| "JSON terminou no meio".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{}' na posição {}", b as char, self.pos))
        }
    }
    fn literal(&mut self, palavra: &str) -> Result<(), String> {
        self.espacos();
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(())
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut saida = String::new();
        loop {
            let b = *self
                .bytes
                .get(self.pos)
                .ok_or("texto JSON sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(saida),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => saida.push('"'),
                        b'\\' => saida.push('\\'),
                        b'/' => saida.push('/'),
                        b'n' => saida.push('\n'),
                        b'r' => saida.push('\r'),
                        b't' => saida.push('\t'),
                        b'b' => saida.push('\u{0008}'),
                        b'f' => saida.push('\u{000c}'),
                        b'u' => {
                            let hex = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or("\\u incompleto")?;
                            let hex = std::str::from_utf8(hex).map_err(|_| "\\u inválido")?;
                            let codigo =
                                u32::from_str_radix(hex, 16).map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            saida.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape JSON desconhecido".to_string()),
                    }
                }
                _ => {
                    // Recompõe o caractere UTF-8 a partir do byte inicial.
                    let inicio = self.pos - 1;
                    let resto = &self.bytes[inicio..];
                    let s = std::str::from_utf8(resto)
                        .map_err(|_| "UTF-8 inválido no JSON")?;
                    let c = s.chars().next().ok_or("texto JSON sem fechar")?;
                    saida.push(c);
                    self.pos = inicio + c.len_utf8();
                }
            }
        }
    }
    fn numero(&mut self) -> Result<f64, String> {
        self.espacos();
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos])
            .map_err(|_| "número inválido")?;
        trecho
            .parse::<f64>()
            .map_err(|_| format!("número inválido: '{}'", trecho))
    }
    fn valor(&mut self) -> Result<Json, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Json::Objeto(pares));
                }
                loop {
                    let chave = self.texto()?;
                    self.esperar(b':')?;
                    let valor = self.valor()?;
                    pares.push((chave, valor));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Json::Objeto(pares));
                        }
                        outro => {
                            return Err(format!(
                                "esperava ',' ou '}}', achei '{}'",
                                outro as char
                            ))
                        }
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Json::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Json::Lista(itens));
                        }
                        outro => {
                            return Err(format!(
                                "esperava ',' ou ']', achei '{}'",
                                outro as char
                            ))
                        }
                    }
                }
            }
            b'"' => Ok(Json::Texto(self.texto()?)),
            b't' => {
                self.literal("true")?;
                Ok(Json::Bool(true))
            }
            b'f' => {
                self.literal("false")?;
                Ok(Json::Bool(false))
            }
            b'n' => {
                self.literal("null")?;
                Ok(Json::Nulo)
            }
            _ => Ok(Json::Numero(self.numero()?)),
        }
    }
}

pub fn analisar(texto: &str) -> Result<Json, String> {
    let mut parser = Parser {
        bytes: texto.as_bytes(),
        pos: 0,
    };
    let valor = parser.valor()?;
    parser.espacos();
    if parser.pos != texto.len() {
        return Err(format!("sobrou conteúdo após o JSON (posição {})", parser.pos));
    }
    Ok(valor)
}
