"""Draws a town as a picture: TOWN=large_town python3 show.py"""

import math, glob, random, os
from PIL import Image, ImageDraw, ImageFont
import plan as P

F = [g for g in glob.glob("/usr/share/fonts/**/*Bold*.ttf", recursive=True) if "DejaVuSans-Bold." in g or "LiberationSans-Bold." in g][0]
X0, Z0, X1, Z1 = P.C["VIEW"]
S = 1.0
A = 2


def T(p):
    return ((p[0] - X0) * S * A, (p[1] - Z0) * S * A)


VEG = (142, 160, 104)
LAND = P.C.get("LAND", (205, 197, 162))
ROADS = P.C.get("ROADS", {2: (58, 60, 68), 1: (104, 74, 60), 0: (132, 92, 62)})


def base():
    I = Image.new("RGB", (int((X1 - X0) * S * A), int((Z1 - Z0) * S * A)), VEG)
    return I, ImageDraw.Draw(I)


def water(d, banks):
    for p, w in RIVERS:
        for r, c in ((w / 2 + 7, (104, 138, 80)), (max(w, 3.5) / 2, (70, 130, 150))):
            d.line([T(q) for q in p], fill=c, width=int(r * 2 * S * A), joint="curve")


def sea(d):
    if not P.SHORE:
        return
    s = [T(q) for q in P.SHORE]
    d.line(s, fill=(238, 220, 170), width=int(34 * S * A), joint="curve")
    d.polygon(s + [T((2500, 1500)), T((-2500, 1500))], fill=(70, 130, 150))


def road(d, p, c):
    w = {2: 10, 1: 7, 0: 4.2}[c]
    d.line([T(q) for q in p], fill=ROADS[c], width=int(w * S * A), joint="curve")


def crossings(roads):
    out = []
    for c, p, *_ in roads:
        for a, b in zip(p, p[1:]):
            for rp, w in RIVERS:
                for e, f in zip(rp, rp[1:]):
                    r = (b[0] - a[0], b[1] - a[1])
                    t = (f[0] - e[0], f[1] - e[1])
                    k = r[0] * t[1] - r[1] * t[0]
                    if abs(k) < 1e-9:
                        continue
                    g = (e[0] - a[0], e[1] - a[1])
                    u = (g[0] * t[1] - g[1] * t[0]) / k
                    v = (g[0] * r[1] - g[1] * r[0]) / k
                    if 0 <= u < 1 and 0 <= v < 1:
                        out.append((a[0] + u * r[0], a[1] + u * r[1]))
    return out


def finish(I, d, roads, labels):
    n = crossings(roads)
    for q in n:
        x, y = T(q)
        r = 7 * S * A
        d.ellipse([x - r, y - r, x + r, y + r], fill=(255, 200, 30), outline=(30, 30, 30), width=3)
    f = ImageFont.truetype(F, int(20 * A))
    for t, x, z in labels:
        d.text(T((x, z)), t, font=f, fill=(25, 25, 25), anchor="mm", stroke_width=4 * A, stroke_fill="white")
    print("bridges", len(n))
    return I.resize((I.width // A, I.height // A), Image.LANCZOS)


def new():
    global RIVERS
    RIVERS = P.RIV
    I, d = base()
    m = Image.new("L", I.size, 0)
    e = ImageDraw.Draw(m)
    for c, p, n in P.roads:
        w = {2: 62, 1: 52, 0: 46}[c]
        e.line([T(q) for q in p], fill=255, width=int(w * S * A), joint="curve")
        for q in p:
            x, y = T(q)
            r = w / 2 * S * A
            e.ellipse([x - r, y - r, x + r, y + r], fill=255)
    from PIL import ImageFilter

    k = (
        m.resize((m.width // 4, m.height // 4))
        .filter(ImageFilter.GaussianBlur(9))
        .point(lambda v: 255 if v > 80 else 0)
        .filter(ImageFilter.GaussianBlur(3))
        .resize(m.size)
    )
    I.paste(LAND, mask=k)
    rnd = random.Random(4)
    if "draw_land" in P.C:
        P.C["draw_land"](d, T, rnd, lambda p, m: P.R.dist(p, 60)[0] > m)
    # fields of the farmers, along the road and never a rectangle
    for cx, cz in P.C.get("FIELDS", []):
        a = rnd.uniform(-0.5, 0.5)
        pts = []
        for k in range(7):
            t = k * 2 * math.pi / 7
            r = rnd.uniform(0.75, 1.1)
            x, z = 46 * r * math.cos(t), 32 * r * math.sin(t)
            pts.append((cx + x * math.cos(a) - z * math.sin(a), cz + x * math.sin(a) + z * math.cos(a)))
        if any(P.wet(q, 10) or (P.R.dist(q)[0] < 9) for q in pts):
            continue
        d.polygon([T(q) for q in pts], fill=(120, 150, 72))
        for k in range(-3, 4):
            u = k * 8
            d.line(
                [
                    T((cx - 34 * math.cos(a) - u * math.sin(a), cz - 34 * math.sin(a) + u * math.cos(a))),
                    T((cx + 34 * math.cos(a) - u * math.sin(a), cz + 34 * math.sin(a) + u * math.cos(a))),
                ],
                fill=(98, 130, 58),
                width=3,
            )
    water(d, 1)
    sea(d)
    for cs, col in P.houses:
        d.polygon([T(c) for c in cs], fill=col)

    # large things
    def oval(c, a, b, h, col):
        d.polygon(
            [
                T(
                    (
                        c[0] + a * math.cos(t / 20 * math.pi) * math.cos(h) - b * math.sin(t / 20 * math.pi) * math.sin(h),
                        c[1] + a * math.cos(t / 20 * math.pi) * math.sin(h) + b * math.sin(t / 20 * math.pi) * math.cos(h),
                    )
                )
                for t in range(40)
            ],
            fill=col,
        )

    def rect(c, w, h, a, col, out=None):
        d.polygon(
            [
                T(
                    (
                        c[0] + x * w / 2 * math.cos(a) - y * h / 2 * math.sin(a),
                        c[1] + x * w / 2 * math.sin(a) + y * h / 2 * math.cos(a),
                    )
                )
                for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))
            ],
            fill=col,
            outline=out,
            width=3,
        )

    def at(n, u, v):
        c, w, h, a = P.BIG[n]
        return (
            c[0] + u * w * math.cos(a) - v * h * math.sin(a),
            c[1] + u * w * math.sin(a) + v * h * math.cos(a),
        )

    P.C["draw_big"](d, T, rect, oval, rnd) if "draw_big" in P.C else [rect(*b, (190, 180, 150), (120, 105, 85)) for b in P.BIG.values()]
    for r in sorted(P.roads, key=lambda r: r[0]):
        road(d, r[1], r[0])
    for q in P.C.get("ROUNDABOUTS", []):
        x, y = T(q)
        r = 20 * S * A
        d.ellipse([x - r, y - r, x + r, y + r], fill=(58, 60, 68))
        r = 11 * S * A
        d.ellipse([x - r, y - r, x + r, y + r], fill=(120, 150, 90))
    return finish(I, d, P.roads, [(q[0], *q[1]) for q in P.Q.values() if q[0]] + P.C.get("LABELS", []))


if __name__ == "__main__":
    new().save(os.environ.get("TOWN", "large_town") + ".png")
