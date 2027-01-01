import json
import os
import sys
import urllib.request
from datetime import datetime, timedelta, timezone

W, H = 240, 118
NUIT, VERRE, CLAIR, GRIS, SOMBRE = "#0b0a10", "#14121b", "#ece9f0", "#8d8896", "#2a2633"
CYAN, VIOLET, BLEU = "#62e6ea", "#8b6cf0", "#3f7dff"
MOIS = "JANV FEVR MARS AVR MAI JUIN JUIL AOUT SEPT OCT NOV DEC".split()
PETIT = {
    "A": "757 55", "B": "656 56", "C": "744 47", "D": "655 56", "E": "746 47", "F": "746 44", "G": "745 57", "H": "557 55", "I": "722 27",
    "J": "111 57", "K": "556 55", "L": "444 47", "M": "577 55", "N": "655 55", "O": "755 57", "P": "757 44", "Q": "755 63", "R": "656 55",
    "S": "747 17", "T": "722 22", "U": "555 57", "V": "555 52", "W": "557 75", "X": "552 55", "Y": "557 22", "Z": "712 47",
    "0": "755 57", "1": "262 27", "2": "717 47", "3": "717 17", "4": "557 11", "5": "747 17", "6": "747 57", "7": "711 11", "8": "757 57",
    "9": "757 17", "+": "027 20", "-": "007 00", ".": "000 02", ",": "000 24", "'": "220 00", " ": "000 00", "/": "112 44", ":": "020 20",
}
GROS = {
    "0": "01110 11011 11011 11011 11011 11011 01110", "1": "00110 01110 00110 00110 00110 00110 01111",
    "2": "01110 11011 00011 00110 01100 11000 11111", "3": "11110 00011 00011 01110 00011 00011 11110",
    "4": "00111 01011 11011 11011 11111 00011 00011", "5": "11111 11000 11110 00011 00011 11011 01110",
    "6": "01110 11000 11110 11011 11011 11011 01110", "7": "11111 00011 00110 00110 01100 01100 01100",
    "8": "01110 11011 11011 01110 11011 11011 01110", "9": "01110 11011 11011 11011 01111 00011 01110",
}
ETOILE = ["000010000", "000010000", "000111000", "111111111", "011111110", "001111100", "001111100", "011101110", "011000110"]
VOLUTE = [
    "........c...........", "........g...........", "........g...........", ".....kkkkkkk........", "...kkwwwwwwwkk......", "..kwwwwwwwwwwwk.....",
    ".kwwkkkkkkkkkwwk..k.", ".kwknnnnnnnnnkwk.kwk", "gkwknccnnnccnkwkgkwk", "gkwknccnnnccnkwkgkwk", "gkwknccnnnccnkwkkwk.", ".kwknnncccnnnkwkwk..",
    ".kwwkkkkkkkkkwwkk...", "..kwwwwwwwwwwwk.....", "...kkkkkkkkkkk......", "..gkwwwwwwwwwkg.....", ".kwkwwssssswwk......", "kwkkwwsssssww" + "k......",
    "kwkkwwwssswwwk......", ".k..kwwwwwwwk.......", ".....kwwkwwk........", ".....kwwkwwk........", ".....kkk.kkk........",
]
BALLON = [
    "....cccccc....", ".....c..c.....", ".....c..c.....", ".....c..c.....", "....c....c....", "...c......c...", "..c........c..", ".cllll..lllc.", ".cllllllllllc.",
    ".clllollllllc.", ".cllllllollc..", "..cllllllllc..", "...cllllllc...", "....cccccc....",
]
ERLEN = [
    "...cccccc...", "....c..c....", "....c..c....", "....c..c....", "....c..c....", "...c....c...", "...c....c...", "..c......c..", "..cllllllc..", ".cllllollllc", ".clollllllllc",
    "cllllllollllc", "ccccccccccccc",
]
EPROUVETTE = ["cccc", "c..c", "c..c", "cllc", "cllc", "cllc", "cllc", "cllc", ".cc."]


class Dessin:
    def __init__(self):
        self.calques = [["", {}]]

    def calque(self, classe=""):
        self.calques.append([classe, {}])

    def point(self, x, y, c):
        if 0 <= x < W and 0 <= y < H:
            self.calques[-1][1][(int(x), int(y))] = c

    def bloc(self, x, y, w, h, c):
        for j in range(int(h)):
            for i in range(int(w)):
                self.point(x + i, y + j, c)

    def carte(self, x, y, lignes, couleurs):
        for j, l in enumerate(lignes):
            for i, c in enumerate(l):
                if c in couleurs:
                    self.point(x + i, y + j, couleurs[c])

    def petit(self, x, y, t, c):
        for s in t.upper():
            accent = s in "ÉÈ"
            p = PETIT.get("E" if accent else s, PETIT[" "]).replace(" ", "")
            for j, v in enumerate(p):
                for i in range(3):
                    if int(v) >> (2 - i) & 1:
                        self.point(x + i, y + j, c)
            if accent:
                self.point(x + 1, y - 2, c)
            x += 4
        return x

    def gros(self, x, y, t, c, k=3):
        for s in t:
            if s == " ":
                x += 2 * k
                continue
            self.carte_k(x, y, GROS[s].split(), c, k)
            x += 6 * k
        return x

    def carte_k(self, x, y, lignes, c, k):
        for j, l in enumerate(lignes):
            for i, v in enumerate(l):
                if v == "1":
                    self.bloc(x + i * k, y + j * k, k, k, c)

    def svg(self, titre, style):
        out = [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{W * 4}" height="{H * 4}" viewBox="0 0 {W} {H}" role="img" aria-label="{titre}" shape-rendering="crispEdges">',
            f"<title>{titre}</title><style>{style}</style>",
            f'<clipPath id="c"><rect width="{W}" height="{H}" rx="4"/></clipPath><g clip-path="url(#c)">',
        ]
        for classe, px in self.calques:
            couleurs = {}
            for (x, y), c in px.items():
                couleurs.setdefault(c, {}).setdefault(y, []).append(x)
            out.append(f'<g class="{classe}">' if classe else "<g>")
            for c, ys in couleurs.items():
                d = ""
                for y in sorted(ys):
                    xs = sorted(ys[y])
                    a = b = xs[0]
                    for x in xs[1:] + [None]:
                        if x == b + 1:
                            b = x
                            continue
                        d += f"M{a} {y}h{b - a + 1}v1h-{b - a + 1}z"
                        a = b = x
                out.append(f'<path fill="{c}" d="{d}"/>')
            out.append("</g>")
        return "\n".join(out + ["</g></svg>"])


def melange(a, b, t):
    u, v = (tuple(int(c[i : i + 2], 16) for i in (1, 3, 5)) for c in (a, b))
    return "#" + "".join(f"{round(p + (q - p) * t):02x}" for p, q in zip(u, v))


def rond(n):
    return min(m * p for p in (1, 10, 100, 1000, 10000, 100000) for m in (4, 6, 8, 10, 12, 16, 20, 24, 30) if n <= m * p)


def jour(d):
    return f"{d.day} {MOIS[d.month - 1]}"


def dessiner(nom, dates, debut, maintenant, accent="#ff1654"):
    n = len(dates)
    d = Dessin()
    trame = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
    haut, bas = NUIT, melange(NUIT, accent, 0.34)
    for y in range(H):
        for x in range(W):
            lampe = max(0, 1 - (((x - 219) / 62) ** 2 + ((y - 12) / 62) ** 2) ** 0.5) * 0.8
            t = max((y / 100) ** 2.4 * 0.75, lampe) * 5
            t = min(5, int(t + trame[(y % 4) * 4 + x % 4] / 16)) / 5
            d.point(x, y, melange(haut, bas, t))
    for y in range(20, 92, 12):
        for x in range(4 if y // 12 % 2 else 14, W, 24):
            d.bloc(x, y, 5, 1, melange(NUIT, accent, 0.1))
    fil = lambda x: 5 + round(3 * (1 - ((x - 120) / 120) ** 2))
    for x in range(W):
        d.point(x, fil(x), GRIS)
    d.bloc(212, 0, 1, 7, SOMBRE)
    d.bloc(216, 0, 1, 7, SOMBRE)

    d.bloc(9, 14, 140, 73, "#050408")
    d.bloc(7, 12, 140, 73, CLAIR)
    d.bloc(10, 15, 134, 65, VERRE)
    for i in range(0, 65):
        for x in range(10 + max(0, 74 - i), 10 + max(0, 92 - i)):
            if x < 144 and (x + i) % 2:
                d.point(x, 15 + i, melange(VERRE, CLAIR, 0.06))
    for x in (28, 122):
        d.bloc(x, fil(x) - 2, 4, 9, accent)
        d.bloc(x + 1, fil(x) - 2, 1, 9, melange(accent, CLAIR, 0.45))
    d.petit(15, 20, "Historique des étoiles", CLAIR)
    semaine = sum(1 for t in dates if maintenant - t <= timedelta(days=7))

    x0, x1, y0, y1 = 31, 138, 34, 68
    plafond = rond(max(n, 1))
    for i in range(5):
        y = y1 - round((y1 - y0) * i / 4)
        if i % 2 == 0:
            t = f"{plafond * i // 4}"
            d.petit(28 - 4 * len(t), y - 2, t, GRIS)
        for x in range(x0, x1 + 1, 1 if i == 0 else 3):
            d.point(x, y, GRIS if i == 0 else SOMBRE)
    duree = max((maintenant - debut).total_seconds(), 86400)
    hauteur = lambda q: y1 - round((y1 - y0) * q / plafond)
    valeurs, j = [], 0
    tri = sorted(dates)
    for x in range(x0, x1 + 1):
        fin = debut + timedelta(seconds=duree * (x - x0) / (x1 - x0))
        while j < n and tri[j] <= fin:
            j += 1
        valeurs.append(hauteur(n if x == x1 else j))
    for i, y in enumerate(valeurs):
        x = x0 + i
        for v in range(y + 1, y1):
            force = 0.5 * (1 - (v - y) / max(1, y1 - y0))
            if trame[(v % 4) * 4 + x % 4] / 16 < force + 0.12:
                d.point(x, v, melange(VERRE, accent, 0.5))
    avant = valeurs[0]
    for i, y in enumerate(valeurs):
        for v in range(min(avant, y), max(avant, y) + 1):
            d.point(x0 + i, v, accent)
        avant = y
    milieu = debut + timedelta(seconds=duree / 2)
    for t, x in ((jour(debut), x0), (jour(milieu), (x0 + x1) // 2 - 2 * len(jour(milieu))), (jour(maintenant), x1 + 2 - 4 * len(jour(maintenant)))):
        d.petit(x, 72, t, GRIS)

    t = f"{n:,}".replace(",", " ")
    k = 3 if len(t) <= 3 else 2
    large = sum(2 * k if c == " " else 6 * k for c in t) + 4 + 9 * 2
    cx = 196
    gx = cx - large // 2
    d.petit(cx - 2 * len(nom), 24, nom, GRIS)
    gy = 34 if k == 3 else 37
    d.gros(gx + 1, gy + 1, t, melange(NUIT, accent, 0.7), k)
    fin = d.gros(gx, gy, t, CLAIR, k)
    texte = "Étoiles sur GitHub" if n > 1 else "Étoile sur GitHub" if n else "Soyez la première"
    d.petit(cx - 2 * len(texte), 62, texte, CLAIR)
    if semaine:
        s = f"+{semaine} cette semaine"
        d.petit(cx - 2 * len(s), 71, s, accent)
    d.calque("e")
    d.carte_k(fin + 3, gy + (1 if k == 3 else -2), ETOILE, accent, 2)
    d.bloc(fin + 3 + 8, gy + (3 if k == 3 else 0), 1, 4, melange(accent, CLAIR, 0.6))

    d.calque()
    d.bloc(207, 6, 15, 2, GRIS)
    d.bloc(205, 8, 19, 6, melange(NUIT, accent, 0.2))
    d.calque("l")
    d.bloc(207, 9, 15, 4, accent)
    d.bloc(208, 9, 6, 1, melange(accent, CLAIR, 0.7))

    d.calque()
    sol = 107
    d.bloc(0, sol, W, 2, melange(SOMBRE, accent, 0.28))
    d.bloc(0, sol + 2, W, H - sol - 2, "#120d15")
    for x in range(0, W, 30):
        d.bloc(x, sol + 3, 1, H - sol, "#08060b")
        d.bloc(x + 12, sol + 5, 6, 1, GRIS)
    bulles = []

    def verrerie(x, lignes, liquide):
        d.carte(x, sol - len(lignes), lignes, {"c": "#b9b4c4", "l": liquide, "o": melange(liquide, CLAIR, 0.6)})
        bulles.append((x + len(lignes[0]) // 2, sol - len(lignes), liquide))

    verrerie(13, BALLON, accent)
    verrerie(34, ERLEN, VIOLET)
    for i, c in enumerate((BLEU, accent, CYAN)):
        d.carte(54 + i * 6, sol - 11, EPROUVETTE, {"c": "#b9b4c4", "l": c})
    d.bloc(52, sol - 7, 20, 1, "#6d5a4a")
    d.bloc(52, sol - 2, 20, 2, "#6d5a4a")
    d.bloc(82, sol - 5, 30, 5, "#3a3644")
    d.bloc(83, sol - 5, 28, 1, accent)
    d.bloc(90, sol - 7, 12, 3, CLAIR)
    d.bloc(91, sol - 6, 10, 1, VIOLET)
    verrerie(122, ERLEN, CYAN)
    d.bloc(151, sol - 2, 22, 2, "#4a4656")
    d.bloc(153, sol - 21, 2, 19, GRIS)
    d.bloc(153, sol - 18, 10, 2, GRIS)
    d.bloc(158, sol - 22, 9, 8, "#4a4656")
    d.bloc(160, sol - 14, 5, 2, "#2f2b39")
    d.calque("l")
    for i in range(10):
        for x in range(162 - i // 2, 163 + i // 2 + 1):
            if (x + i) % 2:
                d.point(x, sol - 12 + i, melange(accent, CLAIR, 0.35))

    d.calque("v")
    vx, vy = 184, sol - 23
    d.carte(vx, vy, VOLUTE, {"k": "#26303f", "w": "#edf2f7", "s": "#cdd7e2", "n": "#1b2735", "g": "#7d8899", "c": CYAN})
    d.calque("y")
    d.bloc(vx + 5, vy + 8, 2, 3, "#1b2735")
    d.bloc(vx + 10, vy + 8, 2, 3, "#1b2735")
    d.bloc(vx + 5, vy + 9, 2, 1, CYAN)
    d.bloc(vx + 10, vy + 9, 2, 1, CYAN)
    for i, (x, y, c) in enumerate(bulles):
        for m in range(3):
            d.calque(f"b b{(i + m * 2) % 5}")
            d.bloc(x - 1 + m % 2 * 2, y - 2, 1 + m % 2, 1 + m % 2, melange(c, CLAIR, 0.3))
    d.calque("p")
    px, py = x1, valeurs[-1]
    d.bloc(px - 2, py - 1, 5, 3, melange(VERRE, accent, 0.55))
    d.bloc(px - 1, py - 2, 3, 5, melange(VERRE, accent, 0.55))
    d.calque()
    d.bloc(px - 1, py - 1, 3, 3, accent)
    d.point(px, py, CLAIR)

    style = (
        "@media (prefers-reduced-motion:no-preference){"
        ".p{animation:p 2s steps(2) infinite}.l{animation:l 7s steps(1) infinite}.y{animation:y 5s steps(1) infinite}"
        ".v{animation:v 3s steps(1) infinite}.e{animation:v 3s steps(1) -1.5s infinite}.b{animation:b 4s steps(9) infinite}"
        ".b1{animation-delay:-.8s}.b2{animation-delay:-1.6s}.b3{animation-delay:-2.4s}.b4{animation-delay:-3.2s}}"
        ".y,.b{opacity:0}"
        "@keyframes p{50%{opacity:.25}}@keyframes l{0%,92%,96%{opacity:1}94%,98%{opacity:.6}}@keyframes y{0%{opacity:0}96%{opacity:1}}"
        "@keyframes v{0%{transform:none}50%{transform:translateY(-1px)}}@keyframes b{0%{opacity:.9;transform:none}80%{opacity:.5}100%{opacity:0;transform:translateY(-14px)}}"
    )
    return d.svg(f"{nom} : {n} étoile{'s' if n > 1 else ''} sur GitHub", style)


def lire(chemin, jeton):
    r = urllib.request.Request(f"https://api.github.com/{chemin}", headers={"Accept": "application/vnd.github.star+json", "Authorization": f"Bearer {jeton}"})
    with urllib.request.urlopen(r, timeout=30) as f:
        return json.load(f)


def main():
    depot, nom, sortie = os.environ["GITHUB_REPOSITORY"], sys.argv[1], sys.argv[2]
    jeton = os.environ["GITHUB_TOKEN"]
    date = lambda t: datetime.fromisoformat(t.replace("Z", "+00:00"))
    debut, dates = date(lire(f"repos/{depot}", jeton)["created_at"]), []
    for page in range(1, 401):
        lot = lire(f"repos/{depot}/stargazers?per_page=100&page={page}", jeton)
        dates += [date(e["starred_at"]) for e in lot]
        if len(lot) < 100:
            break
    with open(sortie, "w", encoding="utf-8") as f:
        f.write(dessiner(nom, dates, debut, datetime.now(timezone.utc), *sys.argv[3:4]))


if __name__ == "__main__":
    main()
