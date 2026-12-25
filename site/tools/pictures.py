"""Makes the WebP files in images/ from the PNG files that pictures.rs drew. They lose nothing.

Needs Pillow: python tools/pictures.py <folder with the PNG files> <folder for the WebP files>
"""

import sys
from pathlib import Path

from PIL import Image

source, target = Path(sys.argv[1]), Path(sys.argv[2])
for file in sorted(source.glob("*.png")):
    picture = Image.open(file).convert("RGB")
    picture.save(target / f"{file.stem}.webp", lossless=True, quality=100, method=6)
    print(file.stem, *picture.size)
