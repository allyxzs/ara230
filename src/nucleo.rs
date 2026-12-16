//! Núcleo: matriz propostas × apoio, termômetro de consenso e recomendação.
//!
//! Apoio de cada membro a cada proposta: -2 bloqueio, -1 contra, 0 neutro,
//! 1 apoio, 2 entusiasmo. Consenso aqui não é unanimidade forçada: bloqueio
//! conta, polarização aparece e a recomendação diz o próximo passo da conversa.

use crate::json::{self, Valor};

#[derive(Debug, Clone)]
pub struct Proposta {
    pub titulo: String,
    pub descricao: String,
    pub apoios: Vec<(String, i32)>, // na ordem dos membros
    pub objecoes: Vec<String>,
    pub soma: i32,
    pub media: f64,
    pub termometro: i32, // 0–100
    pub polarizacao: f64,
    pub bloqueios: usize,
    pub entusiastas: usize,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub decisao: String,
    pub membros: Vec<String>,
    pub propostas: Vec<Proposta>, // já ordenadas (ranking)
    pub recomendacao: String,
    pub observacoes: String,
}

/// Mascara segredos (token=…, senha: …) em qualquer texto de entrada.
pub fn mascarar(texto: &str) -> String {
    let chaves = ["token", "senha", "password", "api_key", "api-key", "segredo", "bearer"];
    let minusculo = texto.to_lowercase();
    let mut saida = String::with_capacity(texto.len());
    let mut i = 0usize;
    let bytes: Vec<char> = texto.chars().collect();
    let minus: Vec<char> = minusculo.chars().collect();
    while i < bytes.len() {
        let mut achou = None;
        for chave in chaves {
            let k: Vec<char> = chave.chars().collect();
            if minus[i..].starts_with(&k) {
                achou = Some(k.len());
                break;
            }
        }
        if let Some(tam) = achou {
            // copia a chave, pula separadores e mascara o valor
            saida.extend(&bytes[i..i + tam]);
            saida.push_str("=***");
            i += tam;
            while i < bytes.len() && matches!(bytes[i], ' ' | ':' | '=') {
                i += 1;
            }
            while i < bytes.len() && !bytes[i].is_whitespace() {
                i += 1;
            }
        } else {
            saida.push(bytes[i]);
            i += 1;
        }
    }
    saida
}

fn texto_de(v: &Valor, campo: &str) -> Result<String, String> {
    v.get(campo)
        .and_then(|x| x.texto())
        .map(|s| mascarar(s.trim()))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("campo '{campo}' ausente ou vazio"))
}

pub fn avaliar(entrada: &str) -> Result<Resultado, String> {
    let raiz = json::parse(entrada)?;
    let decisao = texto_de(&raiz, "decisao")?;
    let membros: Vec<String> = raiz
        .get("membros")
        .and_then(|v| v.lista())
        .ok_or("informe 'membros' como lista de nomes")?
        .iter()
        .map(|v| {
            v.texto()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "membro sem nome".to_string())
        })
        .collect::<Result<_, _>>()?;
    if membros.len() < 3 {
        return Err("negociação em grupo pede ao menos 3 membros".to_string());
    }
    let mut vistos = Vec::new();
    for m in &membros {
        if vistos.contains(&m.to_lowercase()) {
            return Err(format!("membro repetido: {m}"));
        }
        vistos.push(m.to_lowercase());
    }
    let brutas = raiz
        .get("propostas")
        .and_then(|v| v.lista())
        .ok_or("informe 'propostas' como lista")?;
    if brutas.is_empty() {
        return Err("informe ao menos uma proposta".to_string());
    }

    let mut propostas = Vec::new();
    for bruta in brutas {
        let titulo = texto_de(bruta, "titulo")?;
        let descricao = bruta
            .get("descricao")
            .and_then(|v| v.texto())
            .map(|s| mascarar(s.trim()))
            .unwrap_or_default();
        let apoios_obj = bruta
            .get("apoios")
            .ok_or_else(|| format!("proposta '{titulo}' sem 'apoios'"))?;
        let mut apoios = Vec::new();
        for membro in &membros {
            let valor = apoios_obj
                .get(membro)
                .and_then(|v| v.numero())
                .ok_or_else(|| format!("falta o apoio de {membro} em '{titulo}'"))?;
            if valor.fract() != 0.0 || !(-2.0..=2.0).contains(&valor) {
                return Err(format!(
                    "apoio de {membro} em '{titulo}' precisa ser inteiro de -2 a 2"
                ));
            }
            apoios.push((membro.clone(), valor as i32));
        }
        let objecoes: Vec<String> = bruta
            .get("objecoes")
            .and_then(|v| v.lista())
            .map(|l| {
                l.iter()
                    .filter_map(|v| v.texto())
                    .map(|s| mascarar(s.trim()))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let soma: i32 = apoios.iter().map(|(_, a)| a).sum();
        let media = soma as f64 / apoios.len() as f64;
        let termometro = (50.0 + media * 25.0).round().clamp(0.0, 100.0) as i32;
        let variancia = apoios
            .iter()
            .map(|(_, a)| (*a as f64 - media).powi(2))
            .sum::<f64>()
            / apoios.len() as f64;
        let polarizacao = (variancia.sqrt() * 100.0).round() / 100.0;
        let bloqueios = apoios.iter().filter(|(_, a)| *a == -2).count();
        let entusiastas = apoios.iter().filter(|(_, a)| *a == 2).count();
        let status = if bloqueios > 0 {
            "bloqueada"
        } else if termometro >= 75 {
            "consenso"
        } else if polarizacao >= 1.2 {
            "dividida"
        } else if termometro >= 55 {
            "promissora"
        } else {
            "fraca"
        }
        .to_string();
        propostas.push(Proposta {
            titulo,
            descricao,
            apoios,
            objecoes,
            soma,
            media: (media * 100.0).round() / 100.0,
            termometro,
            polarizacao,
            bloqueios,
            entusiastas,
            status,
        });
    }
    // Ranking: sem bloqueio primeiro, depois termômetro, depois menos polarização.
    propostas.sort_by(|a, b| {
        a.bloqueios
            .cmp(&b.bloqueios)
            .then(b.termometro.cmp(&a.termometro))
            .then(a.polarizacao.partial_cmp(&b.polarizacao).unwrap())
            .then(a.titulo.cmp(&b.titulo))
    });

    let topo = &propostas[0];
    let recomendacao = if topo.status == "consenso" {
        format!(
            "Adotar “{}” (termômetro {}): registre a decisão, o prazo de revisão e quem executa.",
            topo.titulo, topo.termometro
        )
    } else if topo.bloqueios == 0 {
        format!(
            "“{}” lidera sem bloqueio (termômetro {}): teste por um ciclo curto e reavalie com quem ficou neutro ou contra.",
            topo.titulo, topo.termometro
        )
    } else {
        format!(
            "Todas as propostas têm bloqueio. Ouça primeiro as objeções de “{}” e emende o texto antes de votar de novo — consenso não se força.",
            topo.titulo
        )
    };
    let observacoes = raiz
        .get("observacoes")
        .and_then(|v| v.texto())
        .map(|s| mascarar(s.trim()))
        .unwrap_or_default();

    Ok(Resultado {
        decisao,
        membros,
        propostas,
        recomendacao,
        observacoes,
    })
}

pub fn demo_json() -> &'static str {
    r#"{
  "decisao": "Formato dos encontros do coletivo de estudos no próximo trimestre",
  "membros": ["Ana", "Beto", "Cida", "Davi", "Elisa", "Fabio"],
  "propostas": [
    {"titulo": "Sábado de manhã, presencial",
     "descricao": "Encontros quinzenais na biblioteca do bairro",
     "apoios": {"Ana": 2, "Beto": 1, "Cida": 2, "Davi": 0, "Elisa": 1, "Fabio": 1},
     "objecoes": ["Davi trabalha alguns sábados"]},
    {"titulo": "Quarta à noite, online",
     "descricao": "Chamada semanal de 1h",
     "apoios": {"Ana": -1, "Beto": 2, "Cida": -2, "Davi": 2, "Elisa": 0, "Fabio": 1},
     "objecoes": ["Cida não tem internet estável à noite"]},
    {"titulo": "Híbrido alternado",
     "descricao": "Um encontro presencial e um online por mês",
     "apoios": {"Ana": 1, "Beto": 1, "Cida": 1, "Davi": 1, "Elisa": 2, "Fabio": 0},
     "objecoes": []},
    {"titulo": "Pausar o trimestre",
     "descricao": "Retomar só no próximo semestre",
     "apoios": {"Ana": -2, "Beto": -1, "Cida": -1, "Davi": 0, "Elisa": -2, "Fabio": -1},
     "objecoes": ["Perde o ritmo do grupo"]}
  ],
  "observacoes": "ata no caderno do coletivo; token=exemplo-secreto não vaza"
}"#
}

pub fn resultado_json(r: &Resultado) -> String {
    let membros: Vec<String> = r.membros.iter().map(|m| json::texto(m)).collect();
    let propostas: Vec<String> = r
        .propostas
        .iter()
        .map(|p| {
            let apoios: Vec<String> = p
                .apoios
                .iter()
                .map(|(m, a)| format!("{}:{}", json::texto(m), a))
                .collect();
            let objecoes: Vec<String> = p.objecoes.iter().map(|o| json::texto(o)).collect();
            format!(
                "{{\"titulo\":{},\"descricao\":{},\"apoios\":{{{}}},\"objecoes\":[{}],\"soma\":{},\"media\":{},\"termometro\":{},\"polarizacao\":{},\"bloqueios\":{},\"entusiastas\":{},\"status\":{}}}",
                json::texto(&p.titulo),
                json::texto(&p.descricao),
                apoios.join(","),
                objecoes.join(","),
                p.soma,
                p.media,
                p.termometro,
                p.polarizacao,
                p.bloqueios,
                p.entusiastas,
                json::texto(&p.status)
            )
        })
        .collect();
    format!(
        "{{\"decisao\":{},\"membros\":[{}],\"propostas\":[{}],\"recomendacao\":{},\"observacoes\":{}}}",
        json::texto(&r.decisao),
        membros.join(","),
        propostas.join(","),
        json::texto(&r.recomendacao),
        json::texto(&r.observacoes)
    )
}

pub fn imprimir(r: &Resultado) -> String {
    let mut out = String::new();
    out.push_str(&format!("Decisão: {}\n", r.decisao));
    out.push_str(&format!("Grupo: {} ({} pessoas)\n\n", r.membros.join(", "), r.membros.len()));
    out.push_str("Ranking das propostas (termômetro de consenso 0–100):\n");
    for (i, p) in r.propostas.iter().enumerate() {
        out.push_str(&format!(
            "  {}. {} — termômetro {} · {} · soma {:+} · polarização {} · bloqueios {}\n",
            i + 1, p.titulo, p.termometro, p.status, p.soma, p.polarizacao, p.bloqueios
        ));
        let celulas: Vec<String> = p
            .apoios
            .iter()
            .map(|(m, a)| format!("{m}:{a:+}"))
            .collect();
        out.push_str(&format!("     matriz: {}\n", celulas.join("  ")));
        for o in &p.objecoes {
            out.push_str(&format!("     objeção: {o}\n"));
        }
    }
    out.push_str(&format!("\nRecomendação: {}\n", r.recomendacao));
    if !r.observacoes.is_empty() {
        out.push_str(&format!("Observações: {}\n", r.observacoes));
    }
    out
}
