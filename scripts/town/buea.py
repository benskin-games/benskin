"""Buea, the town on the slope: `slope-town` in the game. x goes east, z goes south, in metres.

The mountain is in the north. One long road climbs to the old town, an upper road winds along the slope, and
a ring closes the west. That is the shape of the real town; every coordinate is our own."""

import math

RIVERS = []
SHORE = []
SLOPE = ((0, -1250), 26)  # the middle of the mountain, and how strongly the small streets follow its slope

ART = {
    "grande rue": (2, [(170, 780), (128, 715), (150, 650), (184, 585), (186, 520), (178, 450), (128, 350), (52, 250), (0, 140)]),
    "grand boulevard": (2, [(0, 140), (0, 30), (0, -100), (0, -220)]),
    "haut de la rue": (2, [(0, -220), (-44, -310), (-30, -400), (10, -480), (30, -560)]),
    "route du haut": (2, [(30, -560), (130, -556), (230, -510), (330, -430), (440, -372), (530, -300), (616, -292)]),
    "route des jardins": (2, [(330, -430), (262, -340), (196, -250), (240, -160), (252, -70), (190, 0), (236, 66), (340, 96), (420, 190), (462, 310), (440, 430), (384, 522), (300, 590), (240, 600), (184, 585)]),
    "route du vieux bourg": (1, [(30, -560), (-70, -610), (-190, -640), (-320, -626), (-430, -596), (-520, -530)]),
    "boucle ouest": (1, [(0, -160), (-90, -206), (-180, -286), (-290, -330), (-400, -290), (-446, -206), (-380, -140), (-270, -120), (-170, -70), (-84, 10), (0, 40)]),
    "montee du palais": (1, [(-290, -330), (-236, -420), (-262, -520), (-320, -626)]),
    "raccourci": (1, [(-290, -330), (-190, -390), (-90, -430), (10, -480)]),
    "route ouest": (1, [(150, 650), (50, 618), (-70, 640), (-180, 596), (-250, 520), (-330, 450), (-380, 350), (-456, 250), (-490, 130), (-506, 0), (-490, -120), (-446, -206)]),
    "avenue des etudiants": (1, [(-250, 520), (-190, 420), (-70, 350), (52, 250)]),
    "route des ecoles": (1, [(0, 140), (-110, 172), (-230, 150), (-360, 170), (-490, 130)]),
    "traverse": (1, [(128, 350), (230, 316), (340, 340), (462, 310)]),
    "allee du marche": (1, [(0, 90), (172, 68), (236, 66)]),
    "montee est": (1, [(340, 96), (440, 40), (486, -70), (450, -190), (440, -372)]),
}
STRAIGHT = ("grand boulevard", "allee du marche")
MAIN = ("grand boulevard",)

Q = dict(
    gare=("Gare routière", (140, 560), (190, 120), 56, 62, 0.18, "dense"),
    etud=("Étudiants", (-130, 470), (215, 150), 46, 52, 0.26, "dense"),
    march=("Marché", (80, 190), (190, 140), 48, 54, 0.2, "tall"),
    univ=("Université", (-330, 60), (190, 130), 56, 62, 0.16, "villa"),
    ecoles=("Écoles", (-330, 280), (180, 180), 56, 62, 0.26, "dense"),
    centre=("Centre", (20, -60), (190, 190), 54, 60, 0.16, "tall"),
    stade=("Stade", (330, 440), (200, 190), 60, 68, 0.2, "dense"),
    jardin=("Jardins", (-300, -250), (190, 160), 72, 84, 0.12, "villa"),
    est=("Laves", (390, 40), (170, 210), 58, 64, 0.3, "dense"),
    haut=("Quartier haut", (110, -370), (210, 170), 48, 54, 0.32, "dense"),
    bourg=("Vieux bourg", (-190, -540), (240, 130), 46, 50, 0.36, "dense"),
    sud=("", (-60, 620), (230, 90), 58, 66, 0.3, "loose"),
    sudest=("", (330, 540), (150, 90), 66, 74, 0.3, "loose"),
    cote=("", (400, -260), (180, 120), 64, 72, 0.3, "loose"),
    ouest=("", (-470, -60), (90, 210), 62, 70, 0.3, "loose"),
    bout=("", (-460, -580), (130, 80), 66, 70, 0.36, "loose"),
)
BIG = dict(
    gare=((92, 602), 60, 44, -0.25),
    marche=((106, 77), 128, 50, -0.128),
    stade=((257, 524), 124, 98, 0),
    palais=((-275, -430), 46, 44, 0),
)
HILLS = []
FIXED = []
BOUNDS = (-600, 620, -690, 740)
SEED = 7

# for export.py
LIFE = dict(gare=["homes", "trade"], etud=["new-homes", "trade", "old-homes"], march=["trade", "homes"], univ=["estate", "homes"], ecoles=["homes", "old-homes"], centre=["homes", "homes", "trade"], stade=["homes"], jardin=["estate"], est=["new-homes", "old-homes"], haut=["old-homes"], bourg=["old-homes"], sud=["homes", "old-homes"], sudest=["new-homes"], cote=["homes"], ouest=["old-homes", "homes"], bout=["old-homes"])
BIGLIFE = dict(gare="avenue", centre="avenue", march="trade", jardin="estate", haut="avenue", etud="trade")
BIGLIFE["allee du marche"] = "trade"
PAVED = ("jardin",)
QUALITY = {"grand boulevard": 0.85, "allee du marche": 0.45}
OUTSIDE = 1.7  # houses go on along the large roads after the last small street
# short lanes, by their first corner, where the houses of the streets beside them leave no room for a row
QUIET = {(92.4, -444.5), (-246.5, -610.3), (-253.5, -570.0), (87.5, -235.7), (-10.2, -603.7), (-395.6, -609.3), (50.7, -477.2), (537.1, 88.3)}
# lanes, by their first corner, whose rows stay less tight: two old rows side by side were too much for a phone
AIRY = {(-57.8, 340.6)}

# for show.py: the earth is black, so the good roads are light
VIEW = (-760, -900, 780, 830)
LAND = (88, 82, 78)
ROADS = {2: (236, 206, 120), 1: (30, 28, 28), 0: (44, 40, 39)}
WALLS = {"": (206, 176, 138), "villa": (222, 196, 160), "tall": (196, 150, 120)}
TEA = [(600, -160), (655, -60), (655, 50), (620, 130), (590, -390), (700, -250), (690, -150)]
FARM = [(20, 700), (-90, 710), (250, 680), (370, 640), (-330, 560), (-420, 440), (-560, 330), (-590, 200), (530, 480), (560, 350)]
LABELS = [("Forêt et montagne", 0, -790), ("Champs de thé", 640, -60)]


def draw_land(d, T, rnd, free):
    """Lines of the same height, the forest under the mountain, and the fields. `free(p, m)`: no street within m."""
    for k in range(1, 14):
        r = 2000 - k * 135
        d.line([T((r * math.sin(t / 200), -1250 + r * math.cos(t / 200))) for t in range(-140, 141)], fill=(222, 226, 190), width=3)
    for _ in range(9000):
        x, z = rnd.uniform(-760, 780), rnd.uniform(-900, -300)
        if z > -690 + abs(x) * 0.12 + rnd.uniform(0, 90) or not free((x, z), 34):
            continue
        a, b = T((x, z))
        r = rnd.uniform(10, 20)
        d.ellipse([a - r, b - r, a + r, b + r], fill=rnd.choice([(70, 104, 58), (82, 118, 64), (60, 92, 54)]))
    for cx, cz in TEA + FARM:
        is_tea = (cx, cz) in TEA
        ground, row = ((112, 158, 66), (84, 126, 52)) if is_tea else ((150, 160, 84), (120, 130, 66))
        w, h = (46, 36) if is_tea else (34, 22)
        a = math.atan2(cz + 1250, cx) - math.pi / 2
        turned = lambda u, v: (cx + u * math.cos(a) - v * math.sin(a), cz + u * math.sin(a) + v * math.cos(a))
        size = lambda: rnd.uniform(0.85, 1.1)
        edge = [turned(w * size() * math.cos(k * math.pi / 4), h * size() * math.sin(k * math.pi / 4)) for k in range(8)]
        if any(not free(p, 16) for p in edge):
            continue
        d.polygon([T(p) for p in edge], fill=ground)
        for v in range(8 - h, h - 6, 7):
            u = w * math.sqrt(1 - (v / h) ** 2) * 0.85
            d.line([T(turned(-u, v)), T(turned(u, v))], fill=row, width=5)


def draw_big(d, T, rect, oval, rnd):
    def at(n, u, v):
        c, w, h, a = BIG[n]
        return (c[0] + u * w * math.cos(a) - v * h * math.sin(a), c[1] + u * w * math.sin(a) + v * h * math.cos(a))

    for place in BIG.values():
        rect(*place, (178, 168, 142), (110, 98, 82))
    colours = [(176, 72, 52), (60, 104, 140), (196, 150, 60), (90, 130, 96)]
    rect(at("gare", 0, -0.28), 46, 12, BIG["gare"][3], (150, 120, 100))
    for i in range(6):
        rect(at("gare", -0.36 + i * 0.144, 0.18), 5, 14, BIG["gare"][3], rnd.choice(colours))
    for u in (-0.4, -0.24, -0.08, 0.08, 0.24, 0.4):
        for v in (-0.36, -0.18, 0.18, 0.36):
            rect(at("marche", u, v), 8, 7, BIG["marche"][3], rnd.choice(colours))
    c, w, h, a = BIG["stade"]
    oval(c, w / 2, h / 2, a, (150, 140, 132))
    oval(c, w * 0.4, h * 0.38, a, (150, 86, 64))
    oval(c, w * 0.32, h * 0.28, a, (104, 160, 84))
    c, w, h, a = BIG["palais"]
    rect(c, w * 0.9, h * 0.9, a, (126, 164, 92))
    rect(at("palais", 0.2, 0), 12, 26, a, (214, 206, 190))
