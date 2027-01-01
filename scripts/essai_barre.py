import ctypes
import ctypes.wintypes
import json
import os
import subprocess
import sys
import time

import psutil
from PIL import ImageGrab

exe, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
user = ctypes.windll.user32
user.SetProcessDPIAware()
os.makedirs(out, exist_ok=True)
conf = os.path.join(out, "reglages.json")
dock = os.path.join(out, "dock.json")
env = os.environ | {"SHADE_REGLAGES": conf}
WIDE, TALL = user.GetSystemMetrics(0), user.GetSystemMetrics(1)
FAVS = ["Microsoft.Windows.Explorer", "Microsoft.Windows.ControlPanel", "shade:calculatrice", "Microsoft.Windows.Shell.RunDialog"]
faults = []


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", "barre :", name, more if not ok else "", flush=True)
    if not ok:
        faults.append(name)


def until(f, s=6):
    end = time.time() + s
    while time.time() < end:
        if v := f():
            return v
        time.sleep(0.05)
    return f()


def find(cls, title=None):
    h = user.FindWindowW(cls, title)
    return h if h and user.IsWindowVisible(h) else 0


def rect(h):
    v = (ctypes.c_long * 4)()
    user.GetWindowRect(h, v)
    return tuple(v)


def area():
    v = (ctypes.c_long * 4)()
    user.SystemParametersInfoW(0x30, 0, v, 0)
    return tuple(v)


def read():
    with open(dock, encoding="utf-8") as f:
        return json.load(f)


def move(x, y):
    user.SetCursorPos(x, y)
    time.sleep(0.25)


def click(x, y, right=False):
    move(x, y)
    for f in (8, 16) if right else (2, 4):
        user.mouse_event(f, 0, 0, 0, 0)
        time.sleep(0.1)
    time.sleep(0.5)


def press(*keys):
    for c in keys:
        user.keybd_event(c, 0, 0, 0)
        time.sleep(0.03)
    for c in reversed(keys):
        user.keybd_event(c, 0, 2, 0)
    time.sleep(0.25)


def shot(n):
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{n}.png"))


def stop():
    user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
    gone = lambda: not any(q.info["name"] in ("shade.exe", "garde.exe") for q in psutil.process_iter(["name"]))
    return until(gone, 40)


def start(**d):
    check("SHADE fermé avant de commencer", stop())
    with open(conf, "w", encoding="utf-8") as f:
        json.dump({"modules_actifs": False}, f)
    with open(dock, "w", encoding="utf-8") as f:
        json.dump({"remplacer_barre": True, "favoris": [{"nom": f"Favori {i + 1}", "cible": c} for i, c in enumerate(FAVS)]} | d, f)
    subprocess.Popen([exe], env=env)
    until(lambda: find("ShadeDock", "Barre SHADE"), 15)
    move(WIDE // 2, TALL // 2)
    time.sleep(5)
    return rect(find("ShadeDock", "Barre SHADE"))


bar = lambda: find("ShadeDock", "Barre SHADE")
menu = lambda: find("ShadeDock", "Menu SHADE")

pad = subprocess.Popen(["notepad.exe"])
time.sleep(3)
note = user.GetForegroundWindow()
user.ShowWindow(note, 3)

NEAR = {"bas": lambda r: TALL - r[3] == 8, "haut": lambda r: r[1] == 8, "gauche": lambda r: r[0] == 8, "droite": lambda r: WIDE - r[2] == 8}
LEFT = {"bas": lambda a, r: a[3] == r[1] - 8, "haut": lambda a, r: a[1] == r[3] + 8, "gauche": lambda a, r: a[0] == r[2] + 8, "droite": lambda a, r: a[2] == r[0] - 8}
for side in ("gauche", "droite", "haut", "bas"):
    r = start(cote=side)
    flat = side in ("haut", "bas")
    check(f"{side}, contre son bord", NEAR[side](r) and (r[2] - r[0] > r[3] - r[1]) == flat, r)
    check(f"{side}, place réservée", until(lambda: LEFT[side](area(), r)), (area(), r))
    a = area()
    check(f"{side}, fenêtre agrandie à côté", until(lambda: all(abs(x - y) <= 9 for x, y in zip(rect(note), a))), (rect(note), a))
    shot(f"cote-{side}")
    at = (r[0] + 30, (r[1] + r[3]) // 2) if flat else ((r[0] + r[2]) // 2, r[1] + 30)
    click(*at, True)
    m = find("ShadeMenu")
    shot(f"cote-{side}-reglages")
    clear = lambda q: q[2] <= r[0] or q[0] >= r[2] or q[3] <= r[1] or q[1] >= r[3]
    check(f"{side}, menu à côté de la barre", bool(m) and clear(rect(m)), m and (rect(m), r))
    press(0x1B)
    click(*at)
    check(f"{side}, menu SHADE ouvert à côté", bool(until(menu)) and clear(rect(menu())), menu() and (rect(menu()), r))
    time.sleep(1)
    shot(f"cote-{side}-menu")
    press(0x1B)
    end = (r[2] - 50, (r[1] + r[3]) // 2) if flat else ((r[0] + r[2]) // 2, r[3] - 30)
    click(*end)
    c = until(lambda: find("ShadeDock", "Centre SHADE"))
    time.sleep(1)
    shot(f"cote-{side}-centre")
    check(f"{side}, notifications à côté", bool(c) and clear(rect(c)), c and (rect(c), r))
    click(*end)
    second = (r[0] + 30 + 48, at[1]) if flat else (at[0], r[1] + 30 + 48)
    move(*second)
    time.sleep(1)
    shot(f"cote-{side}-survol")
    move(WIDE // 2, TALL // 2)

EDGE = {"bas": (WIDE // 2, TALL - 1), "haut": (WIDE // 2, 0), "gauche": (0, TALL // 2), "droite": (WIDE - 1, TALL // 2)}
for side in ("bas", "gauche", "haut", "droite"):
    start(cote=side, cacher=True)
    check(f"{side}, se cache", until(lambda: not bar()))
    check(f"{side}, rend toute la place", until(lambda: area() == (0, 0, WIDE, TALL)), area())
    check(f"{side}, fenêtre agrandie partout", until(lambda: rect(note)[2] >= WIDE and rect(note)[3] >= TALL and rect(note)[0] <= 0), rect(note))
    shot(f"cachee-{side}")
    move(*EDGE[side])
    check(f"{side}, revient contre le bord", bool(until(bar, 2)))
    time.sleep(1)
    shot(f"cachee-{side}-rappel")
    r = rect(bar())
    check(f"{side}, à sa place", NEAR[side](r), r)
    time.sleep(1)
    check(f"{side}, reste sous la souris", bool(bar()))
    for _ in range(6):
        move(WIDE // 2, TALL // 2)
    check(f"{side}, repart", until(lambda: not bar(), 3))
press(0x5B)
check("touche Windows : la barre cachée revient", bool(until(lambda: menu() and bar(), 3)))
time.sleep(1)
shot("cachee-menu")
press(0x1B)
check("la barre se recache après le menu", until(lambda: not bar(), 4))
subprocess.run([exe, "--reglages"], env=env)
time.sleep(2)
g = find("ShadeReglages")
gx, gy, *_ = rect(g)
click(gx + 100, gy + 66 + 3 * 42 + 18)
shot("reglages-barre")
click(gx + 875, gy + 381)
check("centre de commande : barre visible", until(lambda: read()["cacher"] is False and bar()), read().get("cacher"))
click(gx + 845, gy + 329)
shot("reglages-position")
press(0x26)
press(0x26)
press(0x26)
press(0x26)
press(0x0D)
print("ETAT position", read()["cote"], flush=True)
user.PostMessageW(g, 0x10, 0, 0)

sizes = {}
for s in ("compact", "grand", "normal"):
    r = start(menu=s)
    press(0x5B)
    until(menu)
    time.sleep(1.5)
    m = rect(menu())
    sizes[s] = m[3] - m[1]
    shot(f"menu-{s}")
    if s != "normal":
        press(0x1B)
check("trois hauteurs de menu", sizes["compact"] < sizes["normal"] < sizes["grand"], sizes)
ids = lambda: [p["cible"] for p in read()["favoris"]]
cell = (460 - 24) / 6
spot = lambda n: (int(m[0] + 12 + cell * (n + 0.5)), m[1] + 66 + 40)


def carry(a, b, escape=False):
    move(*spot(a))
    user.mouse_event(2, 0, 0, 0, 0)
    for i in range(1, 16):
        user.SetCursorPos(spot(a)[0] + (spot(b)[0] - spot(a)[0]) * i // 15, spot(a)[1] + 6)
        time.sleep(0.03)
    time.sleep(0.4)
    shot(f"favori-{a}-{b}")
    if escape:
        press(0x1B)
    user.mouse_event(4, 0, 0, 0, 0)
    time.sleep(0.5)


carry(0, 2)
check("favori glissé vers la droite", ids() == [FAVS[1], FAVS[2], FAVS[0], FAVS[3]], ids())
check("le menu reste ouvert après le glisser", bool(menu()))
carry(2, 0)
check("favori glissé vers la gauche", ids() == FAVS, ids())
carry(3, 1, True)
check("Échap annule le glisser", ids() == FAVS and bool(menu()), ids())
click(*spot(2))
calc = lambda: find("ShadeCalcul")
check("un simple clic ouvre le favori", bool(until(calc)) and ids() == FAVS, ids())
user.GetClipboardData.restype = ctypes.c_void_p
ctypes.windll.kernel32.GlobalLock.argtypes = [ctypes.c_void_p]
ctypes.windll.kernel32.GlobalLock.restype = ctypes.c_wchar_p
ctypes.windll.kernel32.GlobalUnlock.argtypes = [ctypes.c_void_p]


def copied():
    press(0x11, ord("C"))
    user.OpenClipboard(None)
    h = user.GetClipboardData(13)
    t = ctypes.windll.kernel32.GlobalLock(h) if h else None
    if h:
        ctypes.windll.kernel32.GlobalUnlock(h)
    user.CloseClipboard()
    return t


def keys(t):
    for c in t:
        v = user.VkKeyScanW(ord(c))
        press(*([0x10] if v >> 8 & 1 else []), v & 0xFF)


time.sleep(1)
shot("calcul-vide")
keys("1250*3,5+10%")
shot("calcul-saisie")
press(0x0D)
shot("calcul-resultat")
check("calculatrice au clavier", copied() == "4812,5", copied())
x0, y0, x1, y1 = rect(calc())
pad_at = lambda i: (int(x0 + 14 + (i % 4 + 0.5) * 75), int(y0 + 186 + (i // 4 + 0.45) * 57))
click(*pad_at(0))
for i in (8, 9, 7, 17, 23):
    click(*pad_at(i))
check("calculatrice à la souris", copied() == "156", copied())
shot("calcul-souris")
keys("5/0")
press(0x0D)
shot("calcul-erreur")
click(x1 - 142 + 15, y0 + 22)
shot("calcul-historique")
click(x0 + 150, y0 + 186 + 50 + 20)
check("calcul repris dans l’historique", copied() == "4812,5", copied())
press(0x1B)
press(0x1B)
check("Échap ferme la calculatrice", until(lambda: not calc()))
press(0x5B)
until(menu)
keys("12*12")
time.sleep(0.6)
shot("menu-calcul")
press(0x0D)
check("calcul depuis le menu", bool(until(calc)) and copied() == "144", copied())
time.sleep(0.5)
shot("calcul-depuis-menu")
subprocess.run([exe, "--calculatrice"], env=env)
check("une seule calculatrice", bool(calc()))
press(0x1B)
press(0x1B)
start()
pad.kill()
check("aucun plantage", not os.path.exists(os.path.join(out, "plantage.txt")))
stop()
if faults:
    sys.exit("échecs : " + ", ".join(faults))
