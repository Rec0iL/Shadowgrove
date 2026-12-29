#!/usr/bin/env python3
"""Draws Shadowgrove's icon (branding/icon.svg) and banner (branding/banner.svg) in the low-poly
style of the Grove family. Shadowgrove's own element is warm lamplight with the dark shadows of trees in it.

    python3 tools/make_logo.py

The banner's lettering needs the font Red Hat Display, so the README shows a JPEG of it. That one and
the PNG icons come from tools/export_logo.sh."""
import math
import os
import random

ROOT = os.path.join(os.path.dirname(__file__), "..")

LIGHT = (-0.45, -0.7, 0.62)  # towards the light: upper left, in front (SVG y points down)
_l = math.sqrt(sum(c * c for c in LIGHT))
LIGHT = tuple(c / _l for c in LIGHT)

# palettes: (dark, light)
TEAL = ("#135447", "#55d6ad")
TEAL_DEEP = ("#0e463c", "#3aae8d")
GLOW = ("#d9782a", "#fff0c2")  # lamplight on a wall: far from the lamp, near it
DARK = ("#17151b", "#2b252b")  # a shadow in it
MINT = "#5fe3bf"
BG = ("#25232c", "#141318")
TRUNK_TEAL = ("#0e463c", "#0a332c")
TRUNK_BROWN = ("#a8714c", "#6b432d")
SLAB = ("#3a3b51", "#2a2b3b")


def rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def hexc(c):
    return "#%02x%02x%02x" % tuple(max(0, min(255, int(round(v)))) for v in c)


def mix(a, b, t):
    a, b = rgb(a), rgb(b)
    return hexc(tuple(x + (y - x) * t for x, y in zip(a, b)))


def shade(palette, n, rnd, spread=0.05):
    """Colour of a facet with normal n: lambert between the palette's dark and light end."""
    i = max(0.0, sum(a * b for a, b in zip(n, LIGHT)))
    i = min(1.0, max(0.0, i ** 1.2 + rnd.uniform(-spread, spread)))
    return mix(palette[0], palette[1], i)


def normal(p1, p2, p3):
    u = [p2[k] - p1[k] for k in range(3)]
    v = [p3[k] - p1[k] for k in range(3)]
    n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    l = math.sqrt(sum(c * c for c in n)) or 1.0
    n = tuple(c / l for c in n)
    return n if n[2] > 0 else tuple(-c for c in n)


def poly(points, fill, extra=""):
    pts = " ".join("%.1f,%.1f" % (p[0], p[1]) for p in points)
    # the stroke in the fill colour closes the hairline seams between facets
    return '<polygon points="%s" fill="%s" stroke="%s" stroke-width="1" stroke-linejoin="round"%s/>' % (pts, fill, fill, extra)


def dome(cx, cy, rx, ry, palette, seed, rings=2, base=6, raw=False):
    """A faceted dome (a tree crown): rings of points around the centre, stitched into triangles,
    each shaded as part of an ellipsoid. `raw`: the facets themselves instead of their drawing."""
    rnd = random.Random(seed)
    rings_pts = [[(cx + rnd.uniform(-0.06, 0.06) * rx, cy + rnd.uniform(-0.06, 0.06) * ry, 1.0, 0.0)]]
    for k in range(1, rings + 1):
        n = base * k
        f = k / rings
        off = rnd.uniform(0, 2 * math.pi / n)
        ring = []
        for i in range(n):
            a = off + 2 * math.pi * i / n + rnd.uniform(-0.18, 0.18) * 2 * math.pi / n
            ff = f * (1 + rnd.uniform(-0.04, 0.03)) if k == rings else f * (1 + rnd.uniform(-0.1, 0.1))
            ring.append((cx + rx * ff * math.cos(a), cy + ry * ff * math.sin(a), math.sqrt(max(0.0, 1 - min(ff, 1.0) ** 2)), a % (2 * math.pi)))
        rings_pts.append(sorted(ring, key=lambda p: p[3]))
    tris = []
    for k in range(1, rings + 1):
        inn, out = rings_pts[k - 1], rings_pts[k]
        if k == 1:
            for j in range(len(out)):
                tris.append((inn[0], out[j], out[(j + 1) % len(out)]))
            continue
        ni, no = len(inn), len(out)
        i = j = 0
        while i < ni or j < no:
            ai = inn[(i + 1) % ni][3] + (2 * math.pi if i + 1 >= ni else 0)
            aj = out[(j + 1) % no][3] + (2 * math.pi if j + 1 >= no else 0)
            if j < no and (i >= ni or aj <= ai):
                tris.append((inn[i % ni], out[j % no], out[(j + 1) % no]))
                j += 1
            else:
                tris.append((inn[i % ni], out[j % no], inn[(i + 1) % ni]))
                i += 1
    depth = min(rx, ry)
    shapes = []
    for t in tris:
        p = [(q[0], q[1], q[2] * depth) for q in t]
        n = normal(*p)
        col = shade(palette, n, rnd)
        shapes.append((t, col, sum(a * b for a, b in zip(n, LIGHT))))
    if raw:
        # The facets themselves: their corners (2D), colours and how lit they are (0 to 1).
        return [([(q[0], q[1]) for q in t], col, max(0.0, light)) for t, col, light in shapes]
    return [poly(t, col) for t, col, _ in shapes]


def trunk(x, top, bottom, w_top, w_bottom, palette, seed):
    """A tapering trunk in two facets (lit side, shadow side)."""
    rnd = random.Random(seed)
    l_top, r_top = x - w_top / 2, x + w_top / 2
    l_bot, r_bot = x - w_bottom / 2, x + w_bottom / 2
    mid_top, mid_bot = x + rnd.uniform(-2, 2), x + rnd.uniform(-3, 3)
    return [
        poly([(l_top, top), (mid_top, top), (mid_bot, bottom), (l_bot, bottom)], palette[0]),
        poly([(mid_top, top), (r_top, top), (r_bot, bottom), (mid_bot, bottom)], palette[1]),
    ]


def scanlines(x0, x1, y, count, color, seed, gap=7, height=3.4, ragged=26, opacity=(0.95, 0.25)):
    """Meshgrove's ground: thin horizontal lines, fading downwards, with ragged ends."""
    rnd = random.Random(seed)
    out = []
    for i in range(count):
        a = x0 + rnd.uniform(0, ragged)
        b = x1 - rnd.uniform(0, ragged)
        op = opacity[0] + (opacity[1] - opacity[0]) * i / max(1, count - 1)
        out.append('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" rx="%.1f" fill="%s" opacity="%.2f"/>' % (a, y + i * gap, b - a, height, height / 2, color, op))
    return out


def icon_svg(name, body, defs=""):
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">
  <title>%s</title>
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="%s"/>
      <stop offset="1" stop-color="%s"/>
    </linearGradient>
    <clipPath id="squircle"><rect x="24" y="24" width="464" height="464" rx="104"/></clipPath>
%s
  </defs>
  <rect x="24" y="24" width="464" height="464" rx="104" fill="url(#bg)"/>
  <g clip-path="url(#squircle)">
%s
  </g>
  <rect x="25" y="25" width="462" height="462" rx="103" fill="none" stroke="#ffffff" stroke-opacity="0.07" stroke-width="2"/>
</svg>
""" % (name, BG[0], BG[1], defs, "\n".join("    " + s for s in body))



def facets(cx, cy, rx, ry, seed, rings, base, colour):
    """A faceted disc whose colour is a function of a facet's centre and a random number."""
    rnd = random.Random(seed + 1000)
    out = []
    for t, _, _ in dome(cx, cy, rx, ry, TEAL, seed, rings=rings, base=base, raw=True):
        c = (sum(p[0] for p in t) / 3, sum(p[1] for p in t) / 3)
        out.append(poly(t, colour(c, rnd.random())))
    return out


def lamplight(cx, cy, r, seed, rings=4, base=7, centre=None, reach=1.05):
    """Lamplight on a wall: a faceted disc, brightest around `centre`."""
    lx, ly = centre or (cx, cy)
    return facets(cx, cy, r, r, seed, rings, base,
                  lambda c, v: mix(GLOW[1], GLOW[0], min(1.0, math.hypot(c[0] - lx, c[1] - ly) / (r * reach)) ** 1.15 * 0.92 + v * 0.08))


def shadow_tree(x, base_y, cy, rx, ry, seed, rings=2, base=7, w=None):
    """The shadow of a tree: trunk and crown, all dark, the facets only just there."""
    w = w or rx * 0.26
    out = trunk(x, cy, base_y, w * 0.8, w * 1.3, (DARK[0], DARK[0]), seed)
    return out + facets(x, cy, rx, ry, seed, rings, base, lambda c, v: mix(DARK[0], DARK[1], v))


def group(lines, attr):
    return ["<g %s>" % attr] + ["  " + s for s in lines] + ["</g>"]


def tree(x, base_y, cy, rx, ry, palette, seed, rings=2, base=7, bark=TRUNK_BROWN, branch=1):
    """A tree on the banner's slab: brown trunk with a branch, faceted crown."""
    w = rx * 0.2
    out = ['<ellipse cx="%.0f" cy="%.0f" rx="%.0f" ry="13" fill="#20212f" opacity="0.75"/>' % (x, base_y + 2, rx * 0.55)]
    if branch:
        bx = x + branch * w * 0.4
        out.append(poly([(bx, cy + ry * 0.75), (bx + branch * rx * 0.45, cy + ry * 0.2), (bx + branch * rx * 0.5, cy + ry * 0.28),
                         (bx + branch * w * 0.2, cy + ry * 0.95)], bark[1] if branch > 0 else bark[0]))
    out += trunk(x, cy + ry * 0.4, base_y, w * 0.75, w * 1.15, bark, seed)
    return out + dome(x, cy, rx, ry, palette, seed + 100, rings=rings, base=base)


# ---- a small tree, and its shadow is a whole grove

def scene():
    """Ground at y = 0, middle at x = 0; everything is cut off at the ground."""
    trees = shadow_tree(-88, 4, -140, 60, 70, 202) + shadow_tree(88, 4, -140, 60, 70, 203) + shadow_tree(0, 4, -186, 78, 90, 204, rings=3, base=6)
    return group(lamplight(0, -146, 178, 201, base=8, centre=(0, -60), reach=1.2) + trees, 'clip-path="url(#ground)"')


GROUND = '    <clipPath id="ground"><rect x="-300" y="-400" width="600" height="400"/></clipPath>'


def icon():
    body = group(scene(), 'transform="translate(256 396) scale(1.04)"')
    body += scanlines(92, 420, 398, 6, MINT, 205)
    body += trunk(256, 346, 399, 15, 22, TRUNK_TEAL, 206)
    body += dome(256, 318, 48, 53, TEAL, 207, rings=2, base=7)
    return icon_svg("Shadowgrove", body, GROUND)


# ---- banners

W, H = 2304, 960
TOP, FRONT, BOTTOM = 748, 800, 872


def slab(x0=1250):
    return ['<rect x="%d" y="%d" width="%d" height="44" fill="#000000" opacity="0.5" filter="url(#soft)"/>' % (x0, BOTTOM, W - x0),
            poly([(x0 + 46, TOP), (W + 4, TOP), (W + 4, FRONT), (x0, FRONT)], SLAB[0]),
            poly([(x0, FRONT), (W + 4, FRONT), (W + 4, BOTTOM), (x0, BOTTOM)], SLAB[1]),
            poly([(x0 + 46, TOP), (x0 + 52, TOP), (x0 + 8, FRONT), (x0, FRONT)], mix(SLAB[0], "#ffffff", 0.12))]


def banner_svg(body, defs, glow):
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %d %d" width="%d" height="%d">
  <title>Shadowgrove</title>
  <defs>
    <radialGradient id="name" cx="590" cy="470" r="620" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#ffb347" stop-opacity="0.34"/>
      <stop offset="0.45" stop-color="#1b8a70" stop-opacity="0.20"/>
      <stop offset="1" stop-color="#1b8a70" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="room" cx="%d" cy="%d" r="%d" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#ffb347" stop-opacity="0.26"/>
      <stop offset="1" stop-color="#ffb347" stop-opacity="0"/>
    </radialGradient>
    <filter id="grain" x="0" y="0" width="100%%" height="100%%">
      <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="7"/>
      <feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 0.05 0"/>
    </filter>
    <filter id="soft" x="-10%%" y="-200%%" width="120%%" height="500%%"><feGaussianBlur stdDeviation="18"/></filter>
%s
  </defs>
  <rect width="%d" height="%d" fill="#17161d"/>
  <rect width="%d" height="%d" fill="url(#room)"/>
  <rect width="%d" height="%d" fill="url(#name)"/>
  <rect width="%d" height="%d" filter="url(#grain)"/>
  <text x="150" y="532" font-family="Red Hat Display" font-weight="600" font-size="172" letter-spacing="-2" fill="#ffffff">Shadowgrove</text>
%s
</svg>
""" % (W, H, W, H, *glow, defs, W, H, W, H, W, H, W, H, "\n".join("  " + s for s in body))


def banner():
    body = group(scene(), 'transform="translate(1800 752) scale(2.1)"')
    body += slab(1290)
    body += tree(1800, 778, 622, 92, 102, TEAL, 301, branch=0)
    body += dome(1410, 742, 58, 46, TEAL_DEEP, 303, rings=2, base=6) + dome(2210, 736, 70, 56, TEAL_DEEP, 304, rings=2, base=6)
    return banner_svg(body, GROUND, (1800, 430, 900))


if __name__ == "__main__":
    for path, text in [("branding/icon.svg", icon()), ("branding/banner.svg", banner())]:
        with open(os.path.join(ROOT, path), "w") as f:
            f.write(text)
        print("wrote", path)
