"""Draws the picture that a link to the site shows: images/share.<language>.png.

Needs Windows 11, for its fonts, and Pillow: python tools/share_picture.py <folder for the pictures>
The colours and the stroke are those of the app in dark (`system.md` 1 to 5).
"""

import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

LAYER, INK, RULE = "#262C29", "#EFF3F1", "#66726B"
COLUMN, LIT, EDGE = "#8F9B94", "#FFC247", "#A17A24"
TILE, TILE_COLUMN = "#1E2420", "#7D8982"
W, H = 1200, 630
ZOOM = 2  # drawn larger, for smooth letters
FONTS = Path("C:/Windows/Fonts")

SENTENCES = {
    "en": (["A task manager for", "Windows that tells you"], "why your PC is slow."),
    "de": (["Ein Task-Manager für", "Windows, der Ihnen sagt,"], "warum Ihr PC langsam ist."),
    "es": (["Un administrador de tareas", "para Windows que te dice"], "por qué tu PC va lento."),
    "fr": (["Un gestionnaire des tâches", "pour Windows qui vous dit"], "pourquoi votre PC est lent."),
    "pt": (["Um gerenciador de tarefas", "para Windows que diz"], "por que seu PC está lento."),
    "ru": (["Диспетчер задач", "для Windows, который говорит,"], "почему тормозит компьютер."),
    "zh": (["这款 Windows 任务管理器", "会告诉你"], "电脑为什么慢。"),
    "ja": (["Windows 用タスク マネージャーが", "伝えるのは、"], "PC が遅い理由。"),
    "he": (["מנהל משימות ל־Windows", "שאומר לכם"], "למה המחשב איטי."),
}


def seen(text):
    """The letters from left to right, as they are seen: Hebrew turned round, Latin words as they are."""
    parts = re.findall(r"[A-Za-z]+|[^A-Za-z]+", text)
    return "".join(part if part[0].isascii() and part[0].isalpha() else part[::-1] for part in reversed(parts))


def variable(size, weight):
    font = ImageFont.truetype(FONTS / "SegUIVar.ttf", size * ZOOM)
    values = {b"Weight": weight, b"Optical size": 36}
    font.set_variation_by_axes([values[axis["name"]] for axis in font.get_variation_axes()])
    return font


def fonts(language, size):
    """The light and the strong letters. Chinese and Japanese have the faces that the app uses."""
    if language == "zh":
        return [ImageFont.truetype(FONTS / name, size * ZOOM) for name in ("msyhl.ttc", "msyhbd.ttc")]
    if language == "ja":
        return [ImageFont.truetype(FONTS / name, size * ZOOM, index=1) for name in ("YuGothL.ttc", "YuGothB.ttc")]
    return variable(size, 350), variable(size, 600)


def draw(language):
    rtl = language == "he"
    lines, subject = SENTENCES[language]
    if rtl:
        light = ImageFont.truetype(FONTS / "segoeuisl.ttf", 84 * ZOOM)
        strong = ImageFont.truetype(FONTS / "seguisb.ttf", 84 * ZOOM)
    else:
        light, strong = fonts(language, 80)
        # A long sentence gets smaller letters, so that every line fits.
        longest = max([light.getlength(line) for line in lines] + [strong.getlength(subject)])
        room = (W - 96 - 48) * ZOOM
        if longest > room:
            light, strong = fonts(language, int(80 * room / longest))

    image = Image.new("RGB", (W * ZOOM, H * ZOOM), LAYER)
    pen = ImageDraw.Draw(image)

    def box(x, y, w, h, colour):
        """A box, counted from the start of the line, so Hebrew is the mirror of English."""
        left = W - x - w if rtl else x
        pen.rectangle([left * ZOOM, y * ZOOM, (left + w) * ZOOM - 1, (y + h) * ZOOM - 1], fill=colour)

    def words(x, y, text, font, colour):
        at = ((W - x if rtl else x) * ZOOM, y * ZOOM)
        anchor = "rs" if rtl else "ls"
        pen.text(at, seen(text) if rtl else text, font=font, fill=colour, anchor=anchor)

    text, hang, ground = 96, 48, 516
    baseline = 122
    for line in lines:
        words(text, baseline, line, light, INK)
        baseline += 94
    words(text, baseline, subject, strong, INK)

    # The light: under the subject, into the margin, round the corner and down to the ground.
    width = round(pen.textlength(subject, font=strong) / ZOOM)
    top = baseline + 20
    box(hang, top, text - hang + width, 9, LIT)
    box(hang, top, 14, ground - top, LIT)
    box(hang + 14, top + 9, 5, ground - top - 9, EDGE)
    for at, high in enumerate((112, 58, 40, 26)):
        box(hang + 271 * (at + 1), ground - high, 19, high, COLUMN)
    box(hang, ground, W - 2 * hang, 2, RULE)

    # The logo at 40, from assets/logo/app.svg, and the name.
    left = W - hang - 40 if rtl else hang
    y = 550
    unit = 40 / 256

    def tile(x1, y1, x2, y2, colour, radius=0):
        area = [(left + x1 * unit) * ZOOM, (y + y1 * unit) * ZOOM, (left + x2 * unit) * ZOOM - 1, (y + y2 * unit) * ZOOM - 1]
        pen.rounded_rectangle(area, radius * unit * ZOOM, fill=colour)

    tile(0, 0, 256, 256, RULE, 40)
    tile(8, 8, 248, 248, TILE, 34)
    tile(32, 176, 64, 248, TILE_COLUMN)
    tile(80, 112, 112, 248, TILE_COLUMN)
    tile(192, 144, 224, 248, TILE_COLUMN)
    tile(80, 32, 224, 56, LIT)
    tile(128, 32, 176, 248, LIT)
    name = ImageFont.truetype(FONTS / "bahnschrift.ttf", 30 * ZOOM)
    at = (left - 16 if rtl else left + 56, y + 31)
    pen.text((at[0] * ZOOM, at[1] * ZOOM), "Tasklumen", font=name, fill=INK, anchor="rs" if rtl else "ls")

    return image.resize((W, H), Image.LANCZOS)



for language in SENTENCES:
    # Few colours, so the file stays small.
    picture = draw(language).quantize(128, dither=Image.Dither.NONE)
    picture.save(Path(sys.argv[1]) / f"share.{language}.png", optimize=True)
