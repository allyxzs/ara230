//! ARA 230 — Negociação em Grupo (CLI + servidor local 127.0.0.1:2300).

use ara230::{grafico, nucleo, web, PORTA, VERSAO};
use std::net::TcpListener;
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 230 · Negociação em Grupo — consenso e decisões coletivas.

Uso: ara230 <comando> [opções]

Comandos:
  demo                          negociação fictícia determinística (offline)
  avaliar ARQUIVO.json          matriz propostas × apoio e termômetro
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:2300
  --version / --help

Apoio por membro: -2 bloqueio, -1 contra, 0 neutro, 1 apoio, 2 entusiasmo.
Tudo local: sem rede externa, sem telemetria, segredos mascarados.
";

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara230 {VERSAO}");
            Ok(())
        }
        "demo" => {
            let r = nucleo::avaliar(nucleo::demo_json())?;
            print!("{}", nucleo::imprimir(&r));
            Ok(())
        }
        "avaliar" => {
            let caminho = resto.first().ok_or("informe o arquivo .json")?;
            let conteudo = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))?;
            let r = nucleo::avaliar(&conteudo)?;
            print!("{}", nucleo::imprimir(&r));
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico escrito em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = resto
                .windows(2)
                .find(|j| j[0] == "--porta")
                .and_then(|j| j[1].parse().ok())
                .unwrap_or(PORTA);
            let ouvinte = TcpListener::bind(("127.0.0.1", porta))
                .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
            println!("ARA 230 Negociação em Grupo em http://127.0.0.1:{porta} (Ctrl+C para parar)");
            for fluxo in ouvinte.incoming() {
                if let Ok(fluxo) = fluxo {
                    std::thread::spawn(move || web::atender(fluxo));
                }
            }
            Ok(())
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
