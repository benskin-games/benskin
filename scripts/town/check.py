"""Looks for faults in a street file: python3 check.py ../../data/towns/large-town.toml"""

import sys
import re, math, collections

L = [
    (
        re.search(r'quarter = "(.*?)"', l)[1],
        re.search(r'life = "(.*?)"', l)[1],
        eval(re.search(r"points = (\[\[.*?\]\])", l)[1]),
    )
    for l in open(sys.argv[1])
    if "points" in l
]
S = [(tuple(a), tuple(b), i) for i, (q, l, p) in enumerate(L) for a, b in zip(p, p[1:])]
adj = collections.defaultdict(list)
for a, b, i in S:
    adj[a].append((b, i))
    adj[b].append((a, i))
seen = set()
comps = []
for s in adj:
    if s in seen:
        continue
    st = [s]
    c = []
    seen.add(s)
    while st:
        u = st.pop()
        c.append(u)
        for v, _ in adj[u]:
            if v not in seen:
                seen.add(v)
                st.append(v)
    comps.append(c)
comps.sort(key=len)
print("components", [len(c) for c in comps], [c[:2] for c in comps[:-1]])
short = [(a, b) for a, b, i in S if math.dist(a, b) < 8]
print("short", len(short), short[:8])
sharp = []
for u, n in adj.items():
    for x in range(len(n)):
        for y in range(x):
            p = [(n[k][0][0] - u[0], n[k][0][1] - u[1]) for k in (x, y)]
            c = (p[0][0] * p[1][0] + p[0][1] * p[1][1]) / (math.hypot(*p[0]) * math.hypot(*p[1]))
            if c > 0.75:
                sharp.append((round(math.degrees(math.acos(min(1, c)))), u))
print("sharp", len(sharp), sorted(sharp)[:40])


def X(a, b, c, d):
    r = (b[0] - a[0], b[1] - a[1])
    s = (d[0] - c[0], d[1] - c[1])
    k = r[0] * s[1] - r[1] * s[0]
    if abs(k) < 1e-9:
        return
    g = (c[0] - a[0], c[1] - a[1])
    u = (g[0] * s[1] - g[1] * s[0]) / k
    v = (g[0] * r[1] - g[1] * r[0]) / k
    return (a[0] + u * r[0], a[1] + u * r[1]) if -1e-6 < u < 1 + 1e-6 and -1e-6 < v < 1 + 1e-6 else None


bad = [
    (x, S[i][:2], S[j][:2])
    for i in range(len(S))
    for j in range(i)
    if not {S[i][0], S[i][1]} & {S[j][0], S[j][1]}
    for x in [X(*S[i][:2], *S[j][:2])]
    if x
]
print("unjoined crossings", len(bad), bad[:6])
print(
    "dead ends",
    sum(len(n) == 1 for n in adj.values()),
    "length",
    sum(math.dist(a, b) for a, b, i in S) / 1000,
)


def d(p, a, b):
    dx, dz = b[0] - a[0], b[1] - a[1]
    L = dx * dx + dz * dz
    t = max(0, min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / L))
    return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dz)


near = []
for a, b, i in S:
    m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    for c, e, j in S:
        if i != j and not {a, b} & {c, e} and d(m, c, e) < 13:
            near.append((round(d(m, c, e)), m))
print("very close", len(near), near[:10])
