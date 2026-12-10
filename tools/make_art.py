"""Draws the calibration app's pictures in the PSP's game menu: ICON0.PNG (144 x 80, the icon in
the list) and PIC1.PNG (480 x 272, the picture behind the menu), into psp/app/assets.

    python tools/make_art.py

tools/make_xmb.py draws them, alike in every Raven Suite app with a PSP part; this names the app
(make_icon.py's APP) and the font, Reader Sans, which the app itself uses too. Needs Pillow.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import make_icon  # noqa: E402
import make_xmb  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent

if __name__ == "__main__":
    make_xmb.write(make_icon.APP, ROOT / "psp" / "app" / "font", ROOT / "psp" / "app" / "assets")
