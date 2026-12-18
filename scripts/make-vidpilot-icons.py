#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# SPDX-FileCopyrightText: 2026 Jareer Abdullah

"""Regenerate VidPilot's binary icons from the mark.

VidPilot's launcher and window icons ship as committed binaries - a .ico for
Windows, PNGs everywhere else - because the toolchains that consume them
want files, not SVGs. This is the one place those binaries are made from: it
renders assets/brand/vidpilot-mark.svg at every size the repo ships and
writes each render over the committed file at its existing path, so nothing
that references an icon by name has to change.

Run it once after cloning, or whenever the mark changes:

    pip install cairosvg pillow
    python3 scripts/make-vidpilot-icons.py
    git add assets android-native/app/src/main/res
    git commit -m "chore(icons): regenerate the VidPilot binaries"
    git push

It writes:

- assets/icons/concat.ico                     the Windows exe and installers
- assets/icons/concat_logo_{512,256,128,64,32,16}.png
- assets/concat_logo_512.png                   the icon set's 512 source
- android-native/.../res/mipmap-{dpi}/ic_launcher.png
  (the legacy launcher PNGs; mipmap-anydpi-v26's adaptive XMLs are what
  every device this app supports - minSdk 26 - actually shows)
"""

import io
import pathlib
import sys

try:
    import cairosvg
except ImportError:
    sys.exit("cairosvg is needed: pip install cairosvg pillow")

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
SVG = ROOT / "assets" / "brand" / "vidpilot-mark.svg"


def render(size: int) -> Image.Image:
    png = cairosvg.svg2png(url=str(SVG), output_width=size, output_height=size)
    return Image.open(io.BytesIO(png)).convert("RGBA")


def main() -> None:
    if not SVG.is_file():
        sys.exit(f"the mark is missing: {SVG}")

    # The Windows icon: one .ico holding every size the shell may ask for.
    imgs = {s: render(s) for s in (16, 32, 48, 64, 128, 256)}
    imgs[256].save(
        ROOT / "assets" / "icons" / "concat.ico",
        format="ICO",
        append_images=[imgs[s] for s in (16, 32, 48, 64, 128)],
        sizes=[(s, s) for s in (16, 32, 48, 64, 128, 256)],
    )

    # The icon set scripts/generate-icons.sh resizes from.
    render(512).save(ROOT / "assets" / "concat_logo_512.png")

    # The committed PNG set (same names generate-icons.sh writes).
    for size in (512, 256, 128, 64, 32, 16):
        render(size).save(ROOT / "assets" / "icons" / f"concat_logo_{size}.png")

    # The legacy launcher PNGs (mdpi 48 through xxxhdpi 192).
    res = ROOT / "android-native" / "app" / "src" / "main" / "res"
    for dpi, size in (("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)):
        render(size).save(res / f"mipmap-{dpi}" / "ic_launcher.png")

    print("VidPilot icons regenerated; commit and push them.")


if __name__ == "__main__":
    main()
