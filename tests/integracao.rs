use ara230::grafico::grafico_svg;
use ara230::nucleo::{avaliar, demo_json, imprimir, mascarar, resultado_json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn demo_ranking_e_termometros() {
    let r = avaliar(demo_json()).unwrap();
    assert_eq!(r.membros.len(), 6);
    assert_eq!(r.propostas[0].titulo, "Sábado de manhã, presencial");
    assert_eq!(r.propostas[0].termometro, 79);
    assert_eq!(r.propostas[0].status, "consenso");
    assert_eq!(r.propostas[1].titulo, "Híbrido alternado");
    assert_eq!(r.propostas[1].termometro, 75);
    // bloqueadas vão para o fim, mesmo com soma maior que a última
    assert_eq!(r.propostas[2].status, "bloqueada");
    assert!(r.recomendacao.contains("Sábado de manhã"));
}

#[test]
fn polarizacao_aparece() {
    let r = avaliar(demo_json()).unwrap();
    let quarta = r
        .propostas
        .iter()
        .find(|p| p.titulo.starts_with("Quarta"))
        .unwrap();
    assert!(quarta.polarizacao > 1.2);
    assert_eq!(quarta.bloqueios, 1);
}

#[test]
fn mascara_segredo() {
    assert_eq!(mascarar("token=abc123 fim"), "token=*** fim");
    let r = avaliar(demo_json()).unwrap();
    assert!(!resultado_json(&r).contains("exemplo-secreto"));
    assert!(!imprimir(&r).contains("exemplo-secreto"));
}

#[test]
fn validacao() {
    assert!(avaliar("{}").is_err());
    let poucos = r#"{"decisao":"x","membros":["A","B"],
      "propostas":[{"titulo":"t","apoios":{"A":1,"B":1}}]}"#;
    assert!(avaliar(poucos).is_err());
    let fora = r#"{"decisao":"x","membros":["A","B","C"],
      "propostas":[{"titulo":"t","apoios":{"A":3,"B":1,"C":1}}]}"#;
    assert!(avaliar(fora).is_err());
    let faltando = r#"{"decisao":"x","membros":["A","B","C"],
      "propostas":[{"titulo":"t","apoios":{"A":1,"B":1}}]}"#;
    assert!(avaliar(faltando).is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    let a = resultado_json(&avaliar(demo_json()).unwrap());
    let b = resultado_json(&avaliar(demo_json()).unwrap());
    assert_eq!(a, b);
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Sábado de manhã"));
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let ouvinte = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for fluxo in ouvinte.incoming() {
            if let Ok(fluxo) = fluxo {
                std::thread::spawn(move || ara230::web::atender(fluxo));
            }
        }
    });
    let pedir = |pedido: &str| -> String {
        let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
        s.write_all(pedido.as_bytes()).unwrap();
        let mut resp = String::new();
        s.read_to_string(&mut resp).unwrap();
        resp
    };
    let health = pedir("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara230\""));
    assert!(health.contains("\"porta\":2300"));
    let demo = pedir("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("Sábado de manhã"));
    let pagina = pedir("GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Matriz propostas"));
    let corpo = demo_json();
    let post = pedir(&format!(
        "POST /api/avaliar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    ));
    assert!(post.contains("\"termometro\":79"));
}
