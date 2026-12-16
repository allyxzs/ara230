//! Página índigo-lima: matriz propostas × apoio e termômetro de consenso,
//! mais o atendimento HTTP local (só stdlib).

use crate::json;
use crate::nucleo::{avaliar, demo_json, resultado_json};
use std::io::{Read, Write};
use std::net::TcpStream;

pub const PAGINA: &str = r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 230 · Negociação em Grupo</title>
<style>
:root{--bg:#141033;--vidro:rgba(150,140,255,.10);--borda:rgba(150,140,255,.28);
--texto:#f2f0ff;--mut:#b9b3ff;--lima:#b6f34d;--indigo:#8b7bff;--rosa:#ff5d73}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--texto);min-height:100vh;
background:radial-gradient(900px 520px at 90% -10%,#3a2a8f 0,transparent 60%),
radial-gradient(700px 500px at -10% 110%,#233d12 0,transparent 55%),var(--bg)}
header{display:flex;gap:14px;align-items:center;padding:22px 30px;flex-wrap:wrap}
.logo{width:52px;height:52px;border-radius:16px;background:linear-gradient(135deg,var(--indigo),var(--lima));
display:grid;place-items:center;font-weight:900;color:#141033;font-size:20px}
h1{margin:0;font-size:26px}header p{margin:2px 0 0;color:var(--mut)}
nav{margin-left:auto;display:flex;gap:8px;flex-wrap:wrap}
nav span{padding:8px 14px;border:1px solid var(--borda);border-radius:999px;background:var(--vidro);font-size:14px}
nav span.ativo{background:var(--lima);color:#141033;font-weight:700;border-color:transparent}
main{display:grid;grid-template-columns:1fr 380px;gap:20px;padding:6px 30px 34px;max-width:1380px;margin:auto}
@media(max-width:900px){main{grid-template-columns:1fr}}
.cartao{background:var(--vidro);border:1px solid var(--borda);border-radius:24px;padding:22px;backdrop-filter:blur(10px)}
h2{margin:0 0 14px;font-size:19px}.mut{color:var(--mut)}
table{border-collapse:separate;border-spacing:6px;width:100%}
th{color:var(--mut);font-size:13px;text-align:left;padding:4px}
td.cel{text-align:center;font-weight:800;border-radius:12px;padding:10px 4px;min-width:52px}
td.titulo{font-weight:700;padding-right:10px}
.p2{background:var(--lima);color:#141033}.p1{background:rgba(182,243,77,.35)}
.p0{background:rgba(150,140,255,.18);color:var(--mut)}
.m1{background:rgba(255,93,115,.30)}.m2{background:var(--rosa);color:#2b0a12}
.termometro{height:26px;border-radius:99px;background:#2a2260;overflow:hidden;margin:8px 0 4px}
.termometro i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,var(--indigo),var(--lima))}
.grande{font-size:64px;font-weight:900;line-height:1}
.pilula{display:inline-block;padding:5px 12px;border-radius:999px;background:rgba(182,243,77,.18);
border:1px solid var(--lima);font-size:13px;font-weight:700}
textarea{width:100%;min-height:200px;background:#100b2a;color:var(--texto);border:1px solid var(--borda);
border-radius:16px;padding:12px;font-family:ui-monospace,monospace;font-size:13px}
button{margin-top:12px;background:linear-gradient(90deg,var(--indigo),var(--lima));border:0;color:#141033;
font-weight:800;padding:12px 20px;border-radius:999px;cursor:pointer}
.rank{display:grid;gap:14px}.rank p{margin:2px 0}
</style></head><body>
<header><div class="logo">230</div>
<div><h1>Negociação em Grupo</h1><p>Consenso e decisões coletivas — matriz de apoio local, nada sai da máquina.</p></div>
<nav><span class="ativo">Matriz</span><span>Termômetro</span><span>Objeções</span><span>Decisão</span></nav></header>
<main>
<section style="display:grid;gap:20px;align-content:start">
<div class="cartao"><h2>Matriz propostas × apoio</h2><p class="mut" id="decisao"></p>
<div style="overflow-x:auto"><table id="matriz"></table></div>
<p class="mut">+2 entusiasmo · +1 apoio · 0 neutro · −1 contra · −2 bloqueio</p></div>
<div class="cartao"><h2>Ranking e termômetros</h2><div class="rank" id="ranking"></div></div>
</section>
<aside style="display:grid;gap:20px;align-content:start">
<div class="cartao"><h2>Consenso do topo</h2><div class="grande" id="topo">–</div>
<p id="recomendacao"></p></div>
<div class="cartao"><h2>Sua negociação (JSON)</h2>
<textarea id="entrada" aria-label="Negociação em JSON"></textarea>
<button id="avaliar">Medir o consenso</button>
<p class="mut">Segredos no texto são mascarados na saída. Bloqueio conta: consenso não se força.</p></div>
</aside></main>
<script>
const $=id=>document.getElementById(id);
const classe=a=>a===2?'p2':a===1?'p1':a===0?'p0':a===-1?'m1':'m2';
function mostrar(r){
 $('decisao').textContent=r.decisao+' — '+r.membros.length+' pessoas';
 $('matriz').innerHTML='<tr><th>Proposta</th>'+r.membros.map(m=>'<th>'+m+'</th>').join('')+'</tr>'+
  r.propostas.map(p=>'<tr><td class="titulo">'+p.titulo+'</td>'+
   r.membros.map(m=>'<td class="cel '+classe(p.apoios[m])+'">'+(p.apoios[m]>0?'+':'')+p.apoios[m]+'</td>').join('')+'</tr>').join('');
 $('ranking').innerHTML=r.propostas.map(p=>'<div><p><b>'+p.titulo+'</b> <span class="pilula">'+p.status+'</span></p>'+
  '<div class="termometro"><i style="width:'+p.termometro+'%"></i></div>'+
  '<p class="mut">termômetro '+p.termometro+' · polarização '+p.polarizacao+' · bloqueios '+p.bloqueios+
  (p.objecoes.length?' · objeção: '+p.objecoes.join('; '):'')+'</p></div>').join('');
 $('topo').textContent=r.propostas[0].termometro;
 $('recomendacao').textContent=r.recomendacao;
}
async function demo(){const r=await (await fetch('/api/demo')).json();mostrar(r.resultado);
 $('entrada').value=JSON.stringify(r.caso,null,2);}
$('avaliar').onclick=async()=>{try{const caso=JSON.parse($('entrada').value);
 const resp=await fetch('/api/avaliar',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(caso)});
 const r=await resp.json();if(!resp.ok)throw new Error(r.erro||'erro');mostrar(r);}
 catch(e){$('recomendacao').textContent='Não deu: '+e.message;}};
demo();
</script></body></html>
"#;

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

pub fn atender(mut fluxo: TcpStream) {
    let mut buf = vec![0u8; 262144];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara230\",\"porta\":2300}",
        ),
        ("GET", "/api/demo") => {
            let resultado = avaliar(demo_json()).map(|r| resultado_json(&r)).unwrap_or_default();
            responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &format!("{{\"caso\":{},\"resultado\":{}}}", demo_json(), resultado),
            );
        }
        ("POST", "/api/avaliar") => match avaliar(&corpo) {
            Ok(r) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &resultado_json(&r),
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}
