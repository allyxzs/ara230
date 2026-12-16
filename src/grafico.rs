//! grafico.svg: termômetros de consenso por proposta (determinístico).

use crate::nucleo::{avaliar, demo_json};

pub fn grafico_svg() -> String {
    let r = avaliar(demo_json()).expect("demo válida");
    let altura = 130 + 66 * r.propostas.len();
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"{altura}\" viewBox=\"0 0 880 {altura}\">\n"
    ));
    svg.push_str(&format!("<rect width=\"880\" height=\"{altura}\" fill=\"#141033\"/>\n"));
    svg.push_str("<text x=\"36\" y=\"50\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#f2f0ff\">Termômetro de consenso</text>\n");
    svg.push_str(&format!(
        "<text x=\"36\" y=\"80\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#b9b3ff\">{}</text>\n",
        crate::json::escapar(&r.decisao)
    ));
    for (i, p) in r.propostas.iter().enumerate() {
        let y = 116 + i * 66;
        let w = p.termometro * 460 / 100;
        let cor = if p.bloqueios > 0 {
            "#ff5d73"
        } else if p.termometro >= 75 {
            "#b6f34d"
        } else {
            "#8b7bff"
        };
        svg.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#f2f0ff\">{}</text>\n",
            y + 18,
            crate::json::escapar(&p.titulo)
        ));
        svg.push_str(&format!(
            "<rect x=\"36\" y=\"{}\" width=\"460\" height=\"16\" rx=\"8\" fill=\"#2a2260\"/>\n",
            y + 26
        ));
        svg.push_str(&format!(
            "<rect x=\"36\" y=\"{}\" width=\"{w}\" height=\"16\" rx=\"8\" fill=\"{cor}\"/>\n",
            y + 26
        ));
        svg.push_str(&format!(
            "<text x=\"512\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#d9d4ff\">{} · {} · polarização {}</text>\n",
            y + 40, p.termometro, p.status, p.polarizacao
        ));
    }
    svg.push_str("</svg>\n");
    svg
}
