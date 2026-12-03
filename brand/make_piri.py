#!/usr/bin/env python3
"""Writes Piri's icons, logos and installer art into brand/ from brand/source/piri-logo.png.

    python3 brand/make_piri.py            # from the repository root

The source is one transparent PNG (the old man with the beard in a blue disc).
Everything else here is made from it: PNG icons, the Windows .ico, the Mac
menu-bar template, SVGs that carry the art, and the WiX dialog bitmaps.
Needs Pillow and NumPy.
"""
import base64, io, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = Image.open(os.path.join(HERE, "source", "piri-logo.png")).convert("RGBA")

BLUE, DEEP, CYAN, PEACH = "#0091BD", "#006E9E", "#93F4FB", "#FAC79C"
INK, CHALK, NIGHT = "#0B1E2D", "#F2F8FB", "#0B1E2D"


def out(*parts):
    p = os.path.join(HERE, *parts)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    return p


def fit(img, size, pad=0.03):
    """`img` scaled to fit a transparent square of `size`, with `pad` all round."""
    inner = max(1, round(size * (1 - 2 * pad)))
    scaled = img.resize((inner, round(inner * img.height / img.width)) if img.width >= img.height else (round(inner * img.width / img.height), inner), Image.LANCZOS)
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    canvas.paste(scaled, ((size - scaled.width) // 2, (size - scaled.height) // 2), scaled)
    return canvas


def png_bytes(img):
    b = io.BytesIO()
    img.save(b, "PNG", optimize=True)
    return b.getvalue()


def data_uri(img):
    """A PNG for an SVG to carry: a 128-colour palette with alpha keeps it small."""
    if img.width >= 96:
        img = img.quantize(colors=128, method=Image.FASTOCTREE, dither=Image.NONE)
    return "data:image/png;base64," + base64.b64encode(png_bytes(img)).decode()


def mono(color):
    """The art as one ink on transparent: the dark lines and the disc's tone, as line art."""
    a = np.asarray(SRC).astype(np.float32)
    lum = (a[..., 0] * .299 + a[..., 1] * .587 + a[..., 2] * .114) / 255
    alpha = a[..., 3] / 255 * np.clip(1.15 - lum, 0, 1)
    rgb = np.array([int(color[i:i + 2], 16) for i in (1, 3, 5)], dtype=np.uint8)
    img = np.zeros(a.shape, dtype=np.uint8)
    img[..., :3] = rgb
    img[..., 3] = (alpha * 255).astype(np.uint8)
    return Image.fromarray(img, "RGBA")


def svg(w, h, body, title):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img">\n'
            f'  <title>{title}</title>\n  {body}\n</svg>\n')


def write(path, text):
    with open(out(path), "w") as f:
        f.write(text)


def image(img, x, y, w, h):
    return f'<image x="{x}" y="{y}" width="{w}" height="{h}" xlink:href="{data_uri(img)}"/>'


def wordmark(x, y, size, fill):
    return (f'<text x="{x}" y="{y}" font-family="Inter, \'Segoe UI\', \'Helvetica Neue\', Arial, sans-serif" '
            f'font-size="{size}" font-weight="700" letter-spacing="-1" fill="{fill}">Piri</text>')


def main():
    # PNG app icons
    for s in (16, 32, 64, 128, 256, 512, 1024):
        fit(SRC, s, 0.04).save(out("icon", "png", f"piri-app-icon-{s}.png"), optimize=True)

    # Windows
    for s in (16, 20, 24, 32, 40, 48, 64, 256):
        fit(SRC, s, 0.02).save(out("icon", "windows", f"piri-{s}.png"), optimize=True)
    fit(SRC, 256, 0.02).save(out("icon", "windows", "piri.ico"), format="ICO", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])

    # Mac menu bar: a template image is black with alpha. The face and beard
    # (what is not the blue disc) with the dark lines left as holes.
    a = np.asarray(SRC).astype(np.int16)
    light = (a[..., 0] > 120) & (a[..., 2] < a[..., 0] + 30) & (a[..., 3] > 128)
    mask = Image.fromarray((light * 255).astype(np.uint8))
    mask = mask.crop(mask.getbbox())
    h = 36
    w = max(1, round(mask.width * h / mask.height))
    mask = mask.resize((w, h), Image.LANCZOS)
    tmpl = Image.new("RGBA", (44, 36), (0, 0, 0, 0))
    tmpl.paste(Image.new("RGBA", (w, h), (0, 0, 0, 255)), ((44 - w) // 2, 0), mask)
    tmpl.save(out("icon", "png", "piri-menubar-template@2x.png"))

    # SVGs that carry the art
    big, small = fit(SRC, 384, 0.04), fit(SRC, 96, 0.02)
    write("icon/piri-app-icon.svg", svg(512, 512, image(big, 0, 0, 512, 512), "Piri"))
    write("icon/piri-app-icon-windows.svg", svg(512, 512, image(big, 0, 0, 512, 512), "Piri"))
    write("logo/piri-favicon.svg", svg(64, 64, image(small, 0, 0, 64, 64), "Piri"))
    mark = fit(SRC, 256, 0.02)
    for tone in ("light", "dark"):
        write(f"logo/piri-mark-{tone}.svg", svg(384, 384, image(mark, 0, 0, 384, 384), "Piri"))
    for name, ink in (("mono", INK), ("mono-white", "#FFFFFF")):
        m = fit(mono(ink), 256, 0.02)
        write(f"logo/piri-mark-{name}.svg", svg(384, 384, image(m, 0, 0, 384, 384), "Piri"))
        write(f"logo/piri-horizontal-{name}.svg", svg(380, 112, image(m, 0, 0, 112, 112) + wordmark(130, 80, 78, ink), "Piri"))
        write(f"logo/piri-stacked-{name}.svg", svg(240, 300, image(m, 24, 0, 192, 192) + wordmark(120, 276, 84, ink).replace('<text ', '<text text-anchor="middle" '), "Piri"))
    for tone, ink in (("light", INK), ("dark", "#FFFFFF")):
        write(f"logo/piri-horizontal-{tone}.svg", svg(380, 112, image(mark, 0, 0, 112, 112) + wordmark(130, 80, 78, ink), "Piri"))
        write(f"logo/piri-stacked-{tone}.svg", svg(240, 300, image(mark, 24, 0, 192, 192) + wordmark(120, 276, 84, ink).replace('<text ', '<text text-anchor="middle" '), "Piri"))

    # WiX dialog bitmaps (24-bit BMP): a night panel with the mark, and a chalk banner.
    try:
        font = ImageFont.truetype("DejaVuSans-Bold.ttf", 30)
    except OSError:
        font = ImageFont.load_default()
    dlg = Image.new("RGB", (493, 312), "#FFFFFF")
    d = ImageDraw.Draw(dlg)
    for y in range(312):  # the panel: a night gradient toward the brand blue
        t = y / 311
        d.line([(0, y), (163, y)], fill=(int(11 + 0 * t), int(30 + 40 * t), int(45 + 60 * t)))
    logo = fit(SRC, 120, 0).convert("RGBA")
    dlg.paste(logo, (22, 44), logo)
    d.text((82, 176), "Piri", fill="#FFFFFF", font=font, anchor="mm")
    dlg.save(out("installer", "windows", "wix-dialog.bmp"), "BMP")
    ban = Image.new("RGB", (493, 58), CHALK)
    d = ImageDraw.Draw(ban)
    d.line([(0, 57), (493, 57)], fill=BLUE, width=1)
    m = fit(SRC, 46, 0).convert("RGBA")
    ban.paste(m, (493 - 46 - 66, 6), m)
    d.text((493 - 62, 30), "Piri", fill=INK, font=font, anchor="lm")
    ban.save(out("installer", "windows", "wix-banner.bmp"), "BMP")


if __name__ == "__main__":
    main()
