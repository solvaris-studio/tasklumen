# Themes

A theme is a set of colors for the whole window. Settings > Theme has eight of them, and "Same as Windows",
which is light or dark as Windows is set. A theme of your own is one text file. This page says how to write
one and how to share it.

If a contrast theme of Windows is on, Tasklumen uses its colors instead of every theme. Your choice comes
back when you turn it off.

## Use a theme file

1. In Settings > Theme, click **Open folder**. The first click makes the folder.
2. Put the file into it. Its name must end in `.json`.
3. Go back to Tasklumen. The theme has a tile next to the others.

The folder is `%LOCALAPPDATA%\Tasklumen\themes`. A portable copy has it beside `tasklumen.exe`, if Windows lets
it write there.

When you save a change to the file, go back to the window: it reads the folder again and shows the new
colors. The colors of the chosen theme are also kept in the settings, so the theme stays if the file is
gone. When you remove Tasklumen, your theme files stay where they are.

## Write a theme

Start with this one. It is Heather, one of the eight, under another name.

```json
{
  "name": "My heather",
  "character": "Muted violet for late evenings.",
  "mode": "dark",
  "accent": "#CDB7F5",
  "mica-a": "#211E29",
  "mica-b": "#27222D",
  "mica-flat": "#24202B",
  "layer": "#302B39",
  "well": "#26222E",
  "raise": "#3C3647",
  "ink": "#F4F1F8",
  "ink-2": "#CEC7D9",
  "ink-3": "#B7AEC5",
  "ink-off": "#7A7189",
  "rule": "#443D50",
  "rule-strong": "#776D88",
  "control-edge": "#958AA8",
  "column": "#A79CBA",
  "column-2": "#9287A5",
  "lit": "#FFC247",
  "lit-edge": "#AA8230",
  "slot": "#14111A",
  "slot-edge": "#A79CBA",
  "tile-1": "#574E67",
  "tile-2": "#494156",
  "tile-3": "#3D3649",
  "critical": "#FFA9A1",
  "shadow": "#08060B"
}
```

| Key | Meaning |
|---|---|
| `name` | the name under the tile, up to 40 characters. A theme must have one |
| `character` | one line about the theme, up to 120 characters |
| `mode` | `light` or `dark`. A theme must have it. It also decides which colors fill the gaps |
| `accent` | buttons that stand out, links, the mark of the chosen page |
| `mica-a`, `mica-b`, `mica-flat` | the ground of the window behind the list of pages |
| `layer` | the ground of the page, of fields and of buttons |
| `well` | a sunken ground: the sorted column, the chosen range of time |
| `raise` | menus, tooltips and dialogs |
| `ink`, `ink-2`, `ink-3`, `ink-off` | text that is read first; text that is read second, and icons; notes and units; text that is switched off |
| `rule`, `rule-strong` | thin lines between areas; the ground line of a chart |
| `control-edge` | the border of buttons and fields |
| `column`, `column-2` | the bars of everything that is not the cause; the same in large numbers |
| `lit`, `lit-edge` | the bar of what slows the PC down, and its shaded side |
| `slot`, `slot-edge` | the ground and the edge around such a bar in a table |
| `tile-1`, `tile-2`, `tile-3` | the map of the memory: apps, background, Windows |
| `critical` | text and icons of actions that end or remove something |
| `shadow` | shadows |

Every color is written as `#RRGGBB`. Names of colors, short forms such as `#FFF` and transparent colors do
not work. The colors of a row under the pointer, of a selected row and of a pressed button are made from
these.

## Colors must be readable

Tasklumen checks a theme when it reads it. The numbers are contrast ratios as WCAG 2 defines them, where 1
is no difference and 21 is black on white.

| Color | On | At least |
|---|---|---|
| `ink` | every ground of the window, also under the pointer and in a selected row | 7 |
| `ink-2` | the same | 4.5 |
| `ink-3` | `layer`, `well`, `mica-a`, `mica-b`, `raise` | 4.5 |
| `ink`, `ink-2` | `tile-1`, `tile-2`, `tile-3` | 4.5 |
| `ink-3` | `tile-1`, `tile-2`, `tile-3` | 3 |
| `critical` | `layer`, `raise` | 4.5 |
| `accent` | `layer`, a selected row | 4.5 |
| `column`, `slot-edge` | `layer`, `well`, a selected row | 3 |
| `column-2` | `layer`, `well` | 3 |
| `column` | `tile-2` | 2 |
| `control-edge` | `layer`, `mica-flat` | 3 |
| `lit` | `slot` | 3 |
| `lit` | `lit-edge` | 2 |
| `lit-edge` | `layer` | 3 |

A color that breaks one of these rules is replaced by that of Light or Dark, whichever fits the `mode`. So
is a color that is missing or is not written as `#RRGGBB`. The theme still works, and Settings names those
colors under the tiles while the theme is chosen. If two colors do not go together, the one that breaks
more rules is replaced.

These files have no tile, and Settings says why:

- a file that is larger than 64 KB,
- a file that is not a JSON object,
- a theme without a name, or with a `mode` that is neither `light` nor `dark`.

Up to 40 files are read, in the order of their names.

## Share a theme

Send the file, or put its text where others can copy it. It holds words and colors only. Tasklumen reads
nothing else from it, no fonts, sizes, paths or links, so a theme from somebody else cannot start a program
or load anything from the internet.

Before you share it, choose the theme in Settings. If no colors are listed under the tiles, others see it as
you wrote it.
