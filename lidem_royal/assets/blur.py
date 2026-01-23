#!/usr/bin/env python3
# blur.py
# À placer dans: lidem_royal/assets/blur.py
# Usage:
#   cd lidem_royal/assets
#   python3 blur.py
# Ou:
#   python3 lidem_royal/assets/blur.py

from __future__ import annotations
from pathlib import Path
from PIL import Image, ImageFilter

# ---- Config ----
INPUT_REL = Path("ui/login_bg.png")      # relatif à assets/
OUTPUT_REL = Path("ui/login_bg_blur.png")     # relatif à assets/
BLUR_RADIUS = 2

def main() -> None:
    # assets/ (le dossier où se trouve ce script)
    assets_dir = Path(__file__).resolve().parent

    src = assets_dir / INPUT_REL
    dst = assets_dir / OUTPUT_REL

    if not src.exists():
        raise FileNotFoundError(
            f"Image introuvable:\n  {src}\n"
            f"Vérifie que le fichier existe dans assets/{INPUT_REL.as_posix()}"
        )

    dst.parent.mkdir(parents=True, exist_ok=True)

    img = Image.open(src).convert("RGBA")
    img = img.filter(ImageFilter.GaussianBlur(radius=BLUR_RADIUS))
    img.save(dst)

    print("OK")
    print("  input :", src.relative_to(assets_dir))
    print("  output:", dst.relative_to(assets_dir))
    print("  radius:", BLUR_RADIUS)

if __name__ == "__main__":
    main()
