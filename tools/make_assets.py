"""Gera print.png e demo.gif (820x460): bancada de marceneiro."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
os.makedirs(RAIZ, exist_ok=True)


def fonte(tam, negrito=False):
    caminho = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
               else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    return ImageFont.truetype(caminho, tam) if os.path.exists(caminho) else ImageFont.load_default()


def cena(quadro=0):
    img = Image.new("RGB", (820, 460), (110, 74, 34))
    d = ImageDraw.Draw(img)
    for y in range(0, 460, 64):
        d.line([(0, y), (820, y)], fill=(100, 67, 31), width=3)
    d.rounded_rectangle([30, 26, 790, 434], 8, fill=(169, 116, 63), outline=(84, 55, 26), width=10)
    for x in range(30, 790, 118):
        d.line([(x, 30), (x, 430)], fill=(138, 90, 46), width=4)
    d.text((64, 48), "Bancada de refatoração", font=fonte(38, True), fill=(46, 28, 14))
    d.text((66, 98), "ARA 722 · passos numerados e verificados", font=fonte(19), fill=(74, 47, 20))
    # morsa prendendo a peça
    d.rounded_rectangle([636, 130, 756, 216], 6, fill=(52, 56, 62))
    d.rectangle([652, 146, 740, 172], fill=(232, 201, 143), outline=(110, 74, 34), width=2)
    d.rectangle([688, 216, 702, 246], fill=(52, 56, 62))
    # peças lixadas numeradas; a da vez ganha o brilho da lixa
    pecas = ["nomear números mágicos (25)", "desaninhar decisões (14)",
             "extrair trechos (33 linhas)", "aplanar aninhamento (5)"]
    for i, texto in enumerate(pecas):
        x = 64 + (i % 2) * 300
        y = 150 + (i // 2) * 104
        cor = (243, 226, 194) if i == quadro % 4 else (232, 201, 143)
        d.rounded_rectangle([x, y, x + 278, y + 84], 5, fill=cor, outline=(110, 74, 34), width=3)
        d.ellipse([x + 12, y + 12, x + 46, y + 46], fill=(84, 55, 26))
        d.text((x + 22, y + 17), str(i + 1), font=fonte(20, True), fill=(243, 226, 194))
        d.text((x + 56, y + 16), texto.split(" (")[0], font=fonte(17, True), fill=(46, 28, 14))
        d.text((x + 56, y + 44), "(" + texto.split(" (")[1], font=fonte(15), fill=(90, 61, 28))
    # lixa deslizando sobre a peça da vez
    i = quadro % 4
    x = 64 + (i % 2) * 300 + (quadro * 17) % 190
    y = 150 + (i // 2) * 104 - 16
    d.rounded_rectangle([x, y, x + 72, y + 20], 4, fill=(120, 90, 70), outline=(70, 50, 36), width=2)
    d.text((64, 392), "38 linhas · complexidade 15 · plano de 6 passos", font=fonte(19), fill=(46, 28, 14))
    return img


cena(3).save(os.path.join(RAIZ, "print.png"))
quadros = [cena(i) for i in range(12)]
quadros[0].save(os.path.join(RAIZ, "demo.gif"), save_all=True,
                append_images=quadros[1:], duration=140, loop=0)
print("print.png e demo.gif gerados em", RAIZ)
