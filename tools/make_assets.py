"""Gera print.png e demo.gif com PIL, refletindo a UI índigo-lima real."""
from PIL import Image, ImageDraw, ImageFont

BG, LIMA, INDIGO, ROSA, TEXTO, MUT, CARTAO = (
    "#141033", "#b6f34d", "#8b7bff", "#ff5d73", "#f2f0ff", "#b9b3ff", "#241a5e")


def fonte(tamanho, negrito=False):
    try:
        return ImageFont.truetype(
            "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf", tamanho)
    except OSError:
        return ImageFont.load_default()


MEMBROS = ["Ana", "Beto", "Cida", "Davi", "Elisa", "Fabio"]
LINHAS = [
    ("Sábado presencial", [2, 1, 2, 0, 1, 1], 79),
    ("Híbrido alternado", [1, 1, 1, 1, 2, 0], 75),
    ("Quarta online", [-1, 2, -2, 2, 0, 1], 58),
    ("Pausar o trimestre", [-2, -1, -1, 0, -2, -1], 21),
]
COR = {2: LIMA, 1: "#4d6b2a", 0: "#2a2260", -1: "#6e2a3a", -2: ROSA}


def cena(destaque=0):
    img = Image.new("RGB", (1280, 800), BG)
    d = ImageDraw.Draw(img)
    d.ellipse((920, -280, 1520, 320), fill="#3a2a8f")
    d.rounded_rectangle((36, 30, 92, 86), 16, fill=LIMA)
    d.text((48, 44), "230", font=fonte(24, True), fill="#141033")
    d.text((112, 32), "Negociação em Grupo", font=fonte(30, True), fill=TEXTO)
    d.text((112, 68), "Consenso e decisões coletivas", font=fonte(17), fill=MUT)
    for i, rotulo in enumerate(["Matriz", "Termômetro", "Objeções", "Decisão"]):
        x = 730 + i * 132
        d.rounded_rectangle((x, 36, x + 120, 72), 18,
                            fill=LIMA if i == 0 else CARTAO, outline="#4a3fa0")
        d.text((x + 14, 45), rotulo, font=fonte(15, i == 0),
               fill="#141033" if i == 0 else TEXTO)
    # matriz
    d.rounded_rectangle((36, 120, 830, 520), 24, fill=CARTAO, outline="#4a3fa0")
    d.text((62, 142), "Matriz propostas × apoio", font=fonte(21, True), fill=TEXTO)
    for j, nome in enumerate(MEMBROS):
        d.text((356 + j * 76, 188), nome, font=fonte(15), fill=MUT)
    for i, (titulo, apoios, _t) in enumerate(LINHAS):
        y = 224 + i * 70
        if i == destaque:
            d.rounded_rectangle((52, y - 8, 814, y + 58), 16, outline=LIMA, width=2)
        d.text((62, y + 12), titulo, font=fonte(17, True), fill=TEXTO)
        for j, a in enumerate(apoios):
            x = 348 + j * 76
            d.rounded_rectangle((x, y, x + 64, y + 50), 12, fill=COR[a])
            rotulo = f"{a:+d}" if a else "0"
            d.text((x + 20, y + 13), rotulo, font=fonte(19, True),
                   fill="#141033" if a in (2, -2) else TEXTO)
    d.text((62, 478), "+2 entusiasmo · +1 apoio · 0 neutro · −1 contra · −2 bloqueio",
           font=fonte(15), fill=MUT)
    # termômetros
    d.rounded_rectangle((36, 544, 830, 764), 24, fill=CARTAO, outline="#4a3fa0")
    d.text((62, 562), "Termômetros de consenso", font=fonte(21, True), fill=TEXTO)
    for i, (titulo, _a, termo) in enumerate(LINHAS):
        y = 604 + i * 38
        d.text((62, y), titulo, font=fonte(15), fill=TEXTO)
        d.rounded_rectangle((300, y + 2, 720, y + 18), 8, fill="#2a2260")
        cor = ROSA if i >= 2 else LIMA
        d.rounded_rectangle((300, y + 2, 300 + int(termo * 4.2), y + 18), 8, fill=cor)
        d.text((732, y), str(termo), font=fonte(16, True), fill=TEXTO)
    # topo
    d.rounded_rectangle((854, 120, 1244, 520), 24, fill=CARTAO, outline="#4a3fa0")
    d.text((880, 142), "Consenso do topo", font=fonte(21, True), fill=TEXTO)
    d.text((880, 196), "79", font=fonte(96, True), fill=LIMA)
    d.text((880, 312), "Sábado de manhã, presencial", font=fonte(19, True), fill=TEXTO)
    d.text((880, 352), "consenso · polarização 0,69", font=fonte(16), fill=MUT)
    d.text((880, 404), "Adotar e registrar: decisão,", font=fonte(17), fill=TEXTO)
    d.text((880, 432), "prazo de revisão e executor.", font=fonte(17), fill=TEXTO)
    d.rounded_rectangle((854, 544, 1244, 764), 24, fill=CARTAO, outline="#4a3fa0")
    d.text((880, 566), "Bloqueio conta", font=fonte(21, True), fill=TEXTO)
    d.text((880, 612), "Quarta online: 1 bloqueio", font=fonte(17), fill="#ffb3bc")
    d.text((880, 646), "Pausar: 2 bloqueios", font=fonte(17), fill="#ffb3bc")
    d.text((880, 700), "Local · 127.0.0.1:2300", font=fonte(16), fill=MUT)
    return img


def main():
    cena().save("assets/print.png")
    quadros = [cena(destaque=i % 4).resize((640, 400)) for i in range(16)]
    quadros[0].save("assets/demo.gif", save_all=True, append_images=quadros[1:],
                    duration=200, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
