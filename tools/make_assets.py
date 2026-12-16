#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) a partir da saída
REAL de `./bin/ara991 demo` — futuros finais e acumuladas parseados.
Cena: encruzilhada de estrada antiga com placas de madeira.
Simulação rotulada, como no resto do agente."""
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
L, A = 820, 460
FD = "/usr/share/fonts/truetype/dejavu/"


def fonte(nome, tam):
    return ImageFont.truetype(FD + nome, tam)


SERIF_B = lambda t: fonte("DejaVuSerif-Bold.ttf", t)  # noqa: E731
SERIF = lambda t: fonte("DejaVuSerif.ttf", t)  # noqa: E731
SERIF_I = lambda t: fonte("DejaVuSerif.ttf", t)  # noqa: E731
MONO = lambda t: fonte("DejaVuSansMono.ttf", t)  # noqa: E731


def ler_demo():
    saida = subprocess.run([str(RAIZ / "bin" / "ara991"), "demo"],
                           capture_output=True, text=True, check=True,
                           cwd=RAIZ).stdout
    folhas = re.findall(r"^  \d+\. \[\w+\] (.+?) — acumulada ([\d,]+)%",
                        saida, re.M)
    if len(folhas) < 5:
        sys.exit("demo inesperada: sem futuros finais")
    return folhas[:5]


def placa(d, x, y, texto, cor, ponta=1):
    w = d.textlength(texto, font=SERIF(15)) + 30
    if ponta > 0:
        d.polygon([(x, y), (x + w, y), (x + w + 14, y + 15), (x + w, y + 30),
                   (x, y + 30)], fill=cor, outline=(94, 61, 24))
        d.text((x + 14, y + 6), texto, font=SERIF(15), fill=(253, 243, 221))
    else:
        d.polygon([(x + 14, y), (x + w + 14, y), (x + w + 14, y + 30),
                   (x + 14, y + 30), (x, y + 15)], fill=cor,
                  outline=(94, 61, 24))
        d.text((x + 24, y + 6), texto, font=SERIF(15), fill=(253, 243, 221))


def cena(folhas, revelar=1.0):
    img = Image.new("RGB", (L, A), (239, 227, 200))
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([636, 18, 700, 82], fill=(232, 201, 106))
    # chão e estradas de terra
    d.polygon([(0, 330), (300, 310), (560, 322), (820, 306), (820, 460),
               (0, 460)], fill=(205, 179, 128))
    d.polygon([(368, 460), (398, 322), (414, 322), (452, 460)],
              fill=(176, 141, 87))
    d.polygon([(398, 326), (120, 252), (96, 272), (388, 348)],
              fill=(176, 141, 87))
    d.polygon([(414, 326), (700, 244), (728, 266), (424, 348)],
              fill=(176, 141, 87))
    for y in range(340, 452, 26):
        d.line([406 + (y - 322) * 0.06, y, 408 + (y - 322) * 0.06, y + 13],
               fill=(138, 106, 66), width=4)
    # árvores
    for cx, cy, r in [(96, 218, 40), (716, 206, 46), (648, 176, 30)]:
        d.rectangle([cx - 6, cy + r - 6, cx + 6, cy + r + 42],
                    fill=(107, 74, 38))
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(143, 174, 106),
                  outline=(125, 101, 64), width=2)
    # poste de placas da encruzilhada
    d.rectangle([318, 128, 330, 330], fill=(107, 74, 38))
    placa(d, 330, 138, "e se…? →", (138, 90, 43), ponta=1)
    placa(d, 188, 178, "← ou então", (169, 118, 63), ponta=-1)
    placa(d, 330, 218, "talvez →", (122, 79, 36), ponta=1)
    d.text((32, 22), "ARA 991 · Encruzilhada Contrafactual",
           font=SERIF_B(25), fill=(76, 58, 32))
    d.text((32, 56), "História Contrafactual — simulação rotulada, premissas fictícias",
           font=SERIF_I(14), fill=(125, 101, 64))
    # tábua dos futuros finais da demo
    d.rounded_rectangle([470, 96, 792, 300], radius=8, fill=(251, 243, 221),
                        outline=(184, 154, 104), width=3)
    d.text((488, 110), "FUTUROS FINAIS DA DEMO", font=MONO(12),
           fill=(125, 101, 64))
    y = 134
    for i, (titulo, pct) in enumerate(folhas, 1):
        if i / len(folhas) > revelar:
            break
        valor = float(pct.replace(",", ".")) / 100
        texto = titulo if len(titulo) <= 30 else titulo[:29] + "…"
        d.text((488, y), f"{i}. {texto}", font=SERIF(14), fill=(76, 58, 32))
        d.rectangle([488, y + 19, 700, y + 27], fill=(226, 210, 174))
        d.rectangle([488, y + 19, 488 + 212 * min(1.0, valor * 2.4), y + 27],
                    fill=(46, 111, 94))
        d.text((708, y + 13), pct + "%", font=MONO(13), fill=(76, 58, 32))
        y += 33
    d.text((32, 424), "Porto Claro, 1890: premissa inventada — nenhum fato afirmado.",
           font=SERIF_I(14), fill=(125, 101, 64))
    return img


def main():
    folhas = ler_demo()
    cena(folhas).save(RAIZ / "assets" / "print.png")
    quadros = [cena(folhas, revelar=p / 5) for p in range(0, 6)]
    quadros += [quadros[-1]] * 4
    quadros[0].save(RAIZ / "assets" / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=460, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
