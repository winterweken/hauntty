"""Drawing primitives for the hauntty mark.

Coordinates are plain SVG user units; nothing here emits a document, only path
data and fragments. `gen_mark.py` is the one caller.
"""
import os

OUT = os.path.dirname(os.path.abspath(__file__))

PALE   = "#F5F2FF"
INK    = "#1A1136"
RED    = "#FF5F6E"
AMBER  = "#FFC94A"
GREEN  = "#5FE08E"
CYAN   = "#4FE3D4"
BLUE   = "#6B8CFF"
VIOLET = "#A86BFF"
ANSI   = [RED, AMBER, GREEN, CYAN, BLUE, VIOLET]


def ghost(cx, top, w, h, lobes=4, dome_ratio=0.58):
    """Ghost silhouette: domed top, straight sides, scalloped hem.

    The bounding box is x:[cx-w/2, cx+w/2], y:[top, top+h]; the lobes hang
    from a hem line one lobe-depth above the bottom of that box.
    """
    left, right = cx - w / 2, cx + w / 2
    depth = w / lobes * 0.64
    hem = top + h - depth
    dome = w * dome_ratio
    sh = top + dome
    kx, ky = 0.5523 * (w / 2), 0.5523 * dome
    d = [f"M {left:.1f},{hem:.1f}", f"L {left:.1f},{sh:.1f}",
         f"C {left:.1f},{sh-ky:.1f} {cx-kx:.1f},{top:.1f} {cx:.1f},{top:.1f}",
         f"C {cx+kx:.1f},{top:.1f} {right:.1f},{sh-ky:.1f} {right:.1f},{sh:.1f}",
         f"L {right:.1f},{hem:.1f}"]
    seg, x = w / lobes, right
    for i in range(lobes):
        nx = right - seg * (i + 1)
        dd = depth * (1.0 if i % 2 == 0 else 0.80)
        d.append(f"C {x:.1f},{hem+dd:.1f} {nx:.1f},{hem+dd:.1f} {nx:.1f},{hem:.1f}")
        x = nx
    d.append("Z")
    return " ".join(d)


def eyes(cx, cy, gap, rx, ry, fill=INK, op=1.0):
    return (f'  <ellipse cx="{cx-gap/2:.1f}" cy="{cy:.1f}" rx="{rx:.1f}" ry="{ry:.1f}" fill="{fill}" opacity="{op}"/>\n'
            f'  <ellipse cx="{cx+gap/2:.1f}" cy="{cy:.1f}" rx="{rx:.1f}" ry="{ry:.1f}" fill="{fill}" opacity="{op}"/>\n')


def write(name, body):
    with open(os.path.join(OUT, name), "w") as f:
        f.write(body)
    print(name)
