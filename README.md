# ARA 230 · Negociação em Grupo

![Demo do ARA 230](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 230">

**Consenso sem achismo: a matriz de apoio do grupo, o termômetro de cada
proposta e quem está bloqueando o quê — tudo local e privado.**

Cada membro marca seu apoio a cada proposta numa escala de −2 (bloqueio) a
+2 (entusiasmo). O ARA 230 cruza a matriz, mede o termômetro de consenso e a
polarização, ordena o ranking **respeitando bloqueios** e recomenda o próximo
passo da conversa. Consenso aqui não é unanimidade forçada: bloqueio conta e
objeção aparece com nome.

## O que faz

- **Matriz propostas × apoio** colorida, membro a membro.
- **Termômetro de consenso** (0–100) e **polarização** (desvio dos apoios)
  por proposta: consenso, promissora, dividida, fraca ou bloqueada.
- **Ranking** que coloca propostas sem bloqueio na frente, mesmo com soma
  menor — quem bloqueia precisa ser ouvido, não atropelado.
- **Recomendação** prática: adotar e registrar, testar um ciclo curto, ou
  emendar o texto ouvindo as objeções antes de votar de novo.
- **Mascara segredos** (`token=`, `senha:` etc.) em qualquer texto de entrada.
- Interface web índigo-lima servida só em `127.0.0.1:2300`, sem crates
  externas — só a biblioteca padrão do Rust.

## Demo (saída real, determinística e offline)

```console
$ ./bin/ara230 demo
Decisão: Formato dos encontros do coletivo de estudos no próximo trimestre
Grupo: Ana, Beto, Cida, Davi, Elisa, Fabio (6 pessoas)

Ranking das propostas (termômetro de consenso 0–100):
  1. Sábado de manhã, presencial — termômetro 79 · consenso · soma +7 · polarização 0.69 · bloqueios 0
     matriz: Ana:+2  Beto:+1  Cida:+2  Davi:+0  Elisa:+1  Fabio:+1
     objeção: Davi trabalha alguns sábados
  2. Híbrido alternado — termômetro 75 · consenso · soma +6 · polarização 0.58 · bloqueios 0
  3. Quarta à noite, online — termômetro 58 · bloqueada · soma +2 · polarização 1.49 · bloqueios 1
  4. Pausar o trimestre — termômetro 21 · bloqueada · soma -7 · polarização 0.69 · bloqueios 2

Recomendação: Adotar “Sábado de manhã, presencial” (termômetro 79): registre
a decisão, o prazo de revisão e quem executa.
```

![Print da interface](assets/print.png)

![Gráfico de termômetros](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Zero crates externas: nada é baixado.

```bash
./bin/ara230 demo                                      # negociação fictícia
./bin/ara230 avaliar exemplo/negociacao-exemplo.json   # sua negociação
./bin/ara230 grafico assets/grafico.svg                # termômetros em SVG
./bin/ara230 serve                                     # http://127.0.0.1:2300
make check                                             # testes + gráfico byte a byte
```

### Formato da negociação

```json
{
  "decisao": "Formato dos encontros do coletivo",
  "membros": ["Ana", "Beto", "Cida"],
  "propostas": [
    {"titulo": "Sábado de manhã, presencial",
     "descricao": "Encontros quinzenais na biblioteca",
     "apoios": {"Ana": 2, "Beto": 1, "Cida": 2},
     "objecoes": ["Beto trabalha alguns sábados"]}
  ]
}
```

Todo membro precisa marcar apoio em toda proposta (inteiro de −2 a 2) —
silêncio não vira consenso por acidente.

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara230","porta":2300}` |
| `GET /api/demo` | negociação fictícia + resultado |
| `POST /api/avaliar` | recebe a negociação em JSON, devolve ranking e termômetros |

## Testes

```bash
make test    # cargo test: núcleo, polarização, mascaramento, servidor
make check   # testes + grafico.svg byte a byte + demo + exemplo
```

## Privacidade

Local e privado por desenho: servidor só em `127.0.0.1`, sem rede externa,
sem CDN, sem telemetria. As posições de cada pessoa não saem da sua máquina;
segredos colados por engano são mascarados na saída.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
