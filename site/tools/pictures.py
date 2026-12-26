"""Makes the WebP files from the PNG files that pictures.rs drew. Those of the site lose nothing.

Needs Pillow: python tools/pictures.py <folder with the PNG files> <images of the site> <images of the README files>
"""

import sys
from pathlib import Path

from PIL import Image

source, site, readme = map(Path, sys.argv[1:4])
for file in sorted(source.glob("*.png")):
    picture = Image.open(file).convert("RGB")
    name, kind, language, theme = file.stem.split(".")
    if kind != "readme":
        picture.save(site / f"{file.stem}.webp", lossless=True, quality=100, method=6)
    elif theme == "dark":
        folder = readme if language == "en" else readme / language
        folder.mkdir(exist_ok=True)
        picture.save(folder / f"{name}.webp", lossless=True, quality=100, method=6)
    print(file.stem, *picture.size)
