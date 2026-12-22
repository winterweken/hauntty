#!/usr/bin/env python3
"""The chosen hauntty mark: Palette Tail with no card behind it.

Two files, because a bare pale ghost disappears on a light page. The viewBox is
cropped tight to the artwork, so whoever places it controls the padding.
"""
from ghostkit import INK, PALE, ANSI, ghost, eyes, write

W, H = 556, 672          # the mark's own bounding box
CX = W / 2
BAND_TOP = 404           # where the hem turns into colour
BODY_DARK = "#231544"    # for a light page


def mark(uid, body, face, seam_op):
    gp = ghost(CX, 0, W, H)
    band_w = W / len(ANSI)
    s = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">
  <defs>
    <clipPath id="hem-{uid}"><path d="{gp}"/></clipPath>
  </defs>
  <path d="{gp}" fill="{body}"/>
  <g clip-path="url(#hem-{uid})">
'''
    for i, col in enumerate(ANSI):
        s += (f'    <rect x="{i*band_w:.1f}" y="{BAND_TOP}" width="{band_w+1:.1f}" '
              f'height="{H + 80 - BAND_TOP}" fill="{col}"/>\n')
    s += (f'    <rect x="0" y="{BAND_TOP}" width="{W}" height="26" '
          f'fill="{INK}" fill-opacity="{seam_op}"/>\n  </g>\n')
    s += eyes(CX, 224, 168, 48, 62, face, 1.0)
    s += f'  <ellipse cx="{CX}" cy="340" rx="34" ry="24" fill="{face}" opacity="0.78"/>\n'
    return s + "</svg>\n"


write("hauntty-mark-on-dark.svg",  mark("d", PALE, INK, 0.16))
write("hauntty-mark-on-light.svg", mark("l", BODY_DARK, PALE, 0.28))
