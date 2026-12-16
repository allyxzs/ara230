//! JSON mínimo (só stdlib): objetos, listas, textos, números, bool e null.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Numero(f64),
    Bool(bool),
    Nulo,
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

struct Leitor {
    chars: Vec<char>,
    i: usize,
}

impl Leitor {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn espiar(&mut self) -> Option<char> {
        self.pular();
        self.chars.get(self.i).copied()
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        if self.espiar() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperado '{c}' na posição {}", self.i))
        }
    }
    fn ler_texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut s = String::new();
        while self.i < self.chars.len() {
            match self.chars[self.i] {
                '"' => {
                    self.i += 1;
                    return Ok(s);
                }
                '\\' => {
                    self.i += 1;
                    let esc = *self.chars.get(self.i).ok_or("escape incompleto")?;
                    match esc {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'u' => {
                            let hex: String =
                                self.chars.iter().skip(self.i + 1).take(4).collect();
                            let n = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            s.push(char::from_u32(n).unwrap_or('�'));
                            self.i += 4;
                        }
                        outro => s.push(outro),
                    }
                    self.i += 1;
                }
                c => {
                    s.push(c);
                    self.i += 1;
                }
            }
        }
        Err("texto não fechado".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar().ok_or("fim inesperado do JSON")? {
            '{' => {
                self.i += 1;
                let mut mapa = BTreeMap::new();
                if self.espiar() == Some('}') {
                    self.i += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                loop {
                    let chave = self.ler_texto()?;
                    self.esperar(':')?;
                    let v = self.valor()?;
                    mapa.insert(chave, v);
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return Ok(Valor::Objeto(mapa));
                        }
                        _ => return Err("esperado ',' ou '}' em objeto".to_string()),
                    }
                }
            }
            '[' => {
                self.i += 1;
                let mut lista = Vec::new();
                if self.espiar() == Some(']') {
                    self.i += 1;
                    return Ok(Valor::Lista(lista));
                }
                loop {
                    lista.push(self.valor()?);
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some(']') => {
                            self.i += 1;
                            return Ok(Valor::Lista(lista));
                        }
                        _ => return Err("esperado ',' ou ']' em lista".to_string()),
                    }
                }
            }
            '"' => Ok(Valor::Texto(self.ler_texto()?)),
            _ => {
                let inicio = self.i;
                while self.i < self.chars.len()
                    && !matches!(self.chars[self.i], ',' | '}' | ']' | ' ' | '\n' | '\t' | '\r')
                {
                    self.i += 1;
                }
                let bruto: String = self.chars[inicio..self.i].iter().collect();
                match bruto.as_str() {
                    "true" => Ok(Valor::Bool(true)),
                    "false" => Ok(Valor::Bool(false)),
                    "null" => Ok(Valor::Nulo),
                    _ => bruto
                        .parse::<f64>()
                        .map(Valor::Numero)
                        .map_err(|_| format!("valor inválido: {bruto}")),
                }
            }
        }
    }
}

pub fn parse(entrada: &str) -> Result<Valor, String> {
    let mut leitor = Leitor {
        chars: entrada.chars().collect(),
        i: 0,
    };
    let v = leitor.valor()?;
    if leitor.espiar().is_some() {
        return Err("conteúdo extra depois do JSON".to_string());
    }
    Ok(v)
}
