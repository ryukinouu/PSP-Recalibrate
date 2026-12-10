"""Draws the calibration app's picture in the PSP's game menu (ICON0.PNG, 144 x 80).

Usage: python make_art.py            (writes psp/app/assets/ICON0.PNG)

The app's tile (make_icon.py) on a dark card, with the app's name beside it in Reader Sans,
the font the app itself uses. Needs Pillow.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_icon  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "psp" / "app" / "assets" / "ICON0.PNG"
FONT = ROOT / "psp" / "app" / "font" / "ReaderSans-Bold.ttf"
REGULAR = ROOT / "psp" / "app" / "font" / "ReaderSans-Regular.ttf"

W, H = 144, 80
SCALE = 4       # drawn larger and made smaller, for smooth edges


def main():
    big = Image.new("RGBA", (W * SCALE, H * SCALE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(big)
    # the card: the theme's ink, a little lighter at the top
    for y in range(H * SCALE):
        t = y / (H * SCALE)
        c = tuple(int(a + (b - a) * t) for a, b in zip((0x1e, 0x23, 0x30), (0x0b, 0x0d, 0x13)))
        draw.line([(0, y), (W * SCALE, y)], fill=c + (255,))
    mask = Image.new("L", big.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, W * SCALE - 1, H * SCALE - 1], radius=14 * SCALE, fill=255)
    big.putalpha(mask)
    card = big.resize((W, H), Image.LANCZOS)

    size = 52
    tile = Image.frombytes("RGBA", (size, size), make_icon.render(size))
    card.alpha_composite(tile, (12, (H - size) // 2))

    text = ImageDraw.Draw(card)
    text.text((72, 31), "Recali-", font=ImageFont.truetype(str(FONT), 17), fill=(0xee, 0xf0, 0xf6, 255), anchor="ls")
    text.text((72, 50), "brate", font=ImageFont.truetype(str(FONT), 17), fill=(0xee, 0xf0, 0xf6, 255), anchor="ls")
    text.text((72, 66), "stick drift fix", font=ImageFont.truetype(str(REGULAR), 10), fill=(0xad, 0xb3, 0xc4, 255), anchor="ls")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    card.save(OUT, optimize=True)
    print(OUT)


if __name__ == "__main__":
    main()
