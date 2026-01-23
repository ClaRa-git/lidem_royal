from __future__ import annotations

import shutil
from pathlib import Path

from PIL import Image

# Extensions d'images "raster" supportées par Pillow (classiques)
IMAGE_EXTS = {".png", ".jpg", ".jpeg", ".webp", ".bmp", ".tiff", ".tif", ".gif"}

# Dossiers autorisés pour la recherche d'assets
ALLOWED_DIRS = {"sprites", "data", "fonts", "sounds", "ui"}


def is_image_file(path: Path) -> bool:
    return path.suffix.lower() in IMAGE_EXTS


def list_all_files(root: Path) -> list[Path]:
    """Liste les fichiers dans les sous-dossiers autorisés uniquement."""
    files = []
    for subdir in ALLOWED_DIRS:
        subdir_path = root / subdir
        if subdir_path.exists() and subdir_path.is_dir():
            files.extend([p for p in subdir_path.rglob("*") if p.is_file()])
    return sorted(files)


def to_posix_rel(path: Path, root: Path) -> str:
    return path.relative_to(root).as_posix()


def backup_file(src: Path, root: Path) -> Path:
    rel = src.relative_to(root)
    dst = root / ".backup" / rel
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src, dst)
    return dst


def resize_image_in_place(img_path: Path, root: Path, width: int, height: int) -> None:
    # Backup avant modification
    backup_path = backup_file(img_path, root)

    with Image.open(img_path) as im:
        # Attention: GIF animé -> Pillow ne resize que le frame courant ici
        resized = im.resize((width, height), resample=Image.Resampling.LANCZOS)

        # Conserver format/paramètres raisonnables
        fmt = (im.format or img_path.suffix.replace(".", "")).upper()

        save_kwargs = {}
        if fmt in {"JPEG", "JPG"}:
            # JPEG ne supporte pas l'alpha
            if resized.mode in ("RGBA", "LA"):
                resized = resized.convert("RGB")
            save_kwargs.update({"quality": 95, "optimize": True})
        elif fmt == "WEBP":
            save_kwargs.update({"quality": 90, "method": 6})
        elif fmt == "PNG":
            save_kwargs.update({"optimize": True})

        resized.save(img_path, format=fmt, **save_kwargs)

    print(f"OK: resized -> {to_posix_rel(img_path, root)} ({width}x{height})")
    print(f"Backup: {to_posix_rel(backup_path, root)}")


def ask_int(prompt: str) -> int:
    while True:
        s = input(prompt).strip()
        if s.isdigit():
            return int(s)
        print("Entre un entier positif.")


def main() -> None:
    root = Path(".").resolve()  # le script est censé être lancé depuis assets/
    files = list_all_files(root)

    if not files:
        print("Aucun fichier trouvé.")
        return

    print("\nFichiers trouvés :")
    for i, p in enumerate(files, start=1):
        print(f"{i}. {to_posix_rel(p, root)}")

    while True:
        choice = input("\nChoisis un numéro (ou 'q' pour quitter) : ").strip().lower()
        if choice in {"q", "quit", "exit"}:
            return
        if not choice.isdigit():
            print("Entre un numéro valide.")
            continue

        idx = int(choice)
        if idx < 1 or idx > len(files):
            print("Numéro hors range.")
            continue

        picked = files[idx - 1]
        rel = to_posix_rel(picked, root)
        print(f"\nSélection: {rel}")

        if not is_image_file(picked):
            print("Ce fichier n'est pas une image (pas de resize). Choisis un autre numéro.")
            continue

        # Lire taille actuelle
        try:
            with Image.open(picked) as im:
                w, h = im.size
                print(f"Taille actuelle: {w}x{h}")
        except Exception as e:
            print(f"Impossible de lire l'image: {e}")
            continue

        new_w = ask_int("Nouvelle width  : ")
        new_h = ask_int("Nouvelle height : ")

        try:
            resize_image_in_place(picked, root, new_w, new_h)
        except Exception as e:
            print(f"Erreur pendant le resize: {e}")


if __name__ == "__main__":
    main()
