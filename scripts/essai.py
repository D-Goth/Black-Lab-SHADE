import ctypes
import json
import os
import subprocess
import sys
import time

import psutil
from PIL import Image, ImageDraw, ImageGrab

exe, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
user = ctypes.windll.user32
user.SetProcessDPIAware()
home = os.path.join(out, "reglages")
folder = os.path.join(out, "dossier")
photos = os.path.join(folder, "Photos")
big = os.path.join(out, "gros")
for d in (home, photos, big):
    os.makedirs(d, exist_ok=True)
for n in ("Rapport 2.pdf", "Rapport 10.pdf", "notes.md", "main.rs", "archive.zip", "été.txt", "漢字.txt"):
    with open(os.path.join(folder, n), "w", encoding="utf-8") as f:
        f.write("Une ligne de texte\n" * 40)
for i in range(30):
    im = Image.new("RGB", (900, 600) if i % 3 else (500, 800), (40 + i * 7, 60, 200 - i * 5))
    ImageDraw.Draw(im).ellipse((100, 100, 400, 400), fill=(250, 200 - i * 6, 60))
    im.save(os.path.join(photos, f"Photo de vacances {i + 1}.jpg"))
for i in range(20000):
    open(os.path.join(big, f"fichier_{i}.txt"), "w").close()
env = os.environ | {"SHADE_REGLAGES": os.path.join(home, "reglages.json")}
faults = []


def write(name, d):
    with open(os.path.join(home, name), "w", encoding="utf-8") as f:
        json.dump(d, f)


def read(name):
    with open(os.path.join(home, name), encoding="utf-8") as f:
        return json.load(f)


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", name, more)
    if not ok:
        faults.append(name)


def until(f, s=12):
    end = time.time() + s
    while time.time() < end and not f():
        time.sleep(0.01)
    return bool(f())


def press(*keys):
    for k in keys:
        user.keybd_event(k, 0, 0, 0)
    for k in reversed(keys):
        user.keybd_event(k, 0, 2, 0)
    time.sleep(0.35)


def click(x, y, right=False):
    user.SetCursorPos(x, y)
    time.sleep(0.15)
    for f in (0x8, 0x10) if right else (0x2, 0x4):
        user.mouse_event(f, 0, 0, 0, 0)
    time.sleep(0.5)


def shot(name):
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{name}.png"))


def find(cls, title=None):
    h = user.FindWindowW(cls, title)
    return h if h and user.IsWindowVisible(h) else 0


def modules():
    h, n = 0, 0
    while h := user.FindWindowExW(None, h, "ShadeModule", None):
        n += bool(user.IsWindowVisible(h))
    return n


def area():
    r = (ctypes.c_long * 4)()
    user.SystemParametersInfoW(0x30, 0, r, 0)
    return tuple(r)


def rect(h):
    r = (ctypes.c_long * 4)()
    user.GetWindowRect(h, r)
    return tuple(r)


def bar():
    return bool(user.IsWindowVisible(user.FindWindowW("Shell_TrayWnd", None)))


def title(h):
    t = ctypes.create_unicode_buffer(300)
    user.GetWindowTextW(h, t, 300)
    return t.value


def weigh(p, label, during=None, seconds=5):
    q = psutil.Process(p.pid)
    q.cpu_percent()
    end = time.time() + seconds
    while time.time() < end:
        if during:
            during()
        time.sleep(0.05)
    print(f"MESURE {label} : {q.memory_info().private / 2**20:.1f} Mo privés, {q.cpu_percent() / psutil.cpu_count():.2f} % du processeur, {q.num_threads()} fils")


def timed(args):
    at = time.perf_counter()
    subprocess.Popen([exe, *args], env=env)
    until(lambda: find("ShadeFichiers"))
    return (time.perf_counter() - at) * 1000


start = area()
print(f"MESURE explorer.exe : {sum(p.memory_info().private for p in psutil.process_iter(['name']) if p.info['name'] == 'explorer.exe') / 2**20:.1f} Mo privés")
for _ in range(2):
    print(f"MESURE explorateur seul : fenêtre affichée en {timed([folder]):.0f} ms")
    time.sleep(1)
    user.PostMessageW(find("ShadeFichiers"), 0x10, 0, 0)
    until(lambda: not user.FindWindowW("ShadeHote", None))
check("l’explorateur seul se ferme complètement", not user.FindWindowW("ShadeHote", None))

write("reglages.json", {"modules_actifs": True, "taille": 60, "meteo": {"ville": "Paris"}})
pad = subprocess.Popen(["notepad.exe"])
p = subprocess.Popen([exe], env=env)
check("barre et modules dans un seul programme", until(lambda: find("ShadeDock", "Barre SHADE") and modules() == 9), modules())
time.sleep(6)
shot("1-ensemble")
weigh(p, "barre et modules")
print(f"MESURE explorateur dans l’appli : fenêtre affichée en {timed(['--fichiers', folder]):.0f} ms")
time.sleep(2)
f = find("ShadeFichiers")
check("fenêtre au premier plan", user.GetForegroundWindow() == f)
x, y, *_ = rect(f)

click(x + 420, y + 260, True)
check("menu en verre", bool(find("ShadeMenu")))
shot("2-menu")
press(0x1B)
check("Échap ferme le menu", not find("ShadeMenu") and user.GetForegroundWindow() == f)
click(x + 420, y + 500, True)
press(0x28)
press(0x27)
shot("3-sous-menu")
press(0x1B)
press(0x1B)
click(x + 420, y + 260, True)
click(x + 260, y + 540)
check("un clic ailleurs ferme le menu", not find("ShadeMenu"))

press(0x11, 0x10, ord("N"))
for c in "ESSAI":
    press(ord(c))
press(0x0D)
check("nouveau dossier et renommage", until(lambda: os.path.isdir(os.path.join(folder, "essai"))))
time.sleep(1.2)
press(ord("N"))
press(0x11, ord("C"))
time.sleep(1.2)
press(ord("P"))
press(0x0D)
time.sleep(1)
press(0x11, ord("V"))
check("copier et coller", until(lambda: os.path.exists(os.path.join(photos, "notes.md"))))
time.sleep(1.5)
for n, v in enumerate(("details", "liste", "icones", "tuiles", "galerie")):
    press(0x11, 0x10, ord(str(n + 1)))
    time.sleep(2.5)
    shot(f"4-vue-{v}")
    weigh(p, f"vue {v}", seconds=1)
check("vue gardée pour ce dossier", "galerie" in read("fichiers.json")["vues"].values(), read("fichiers.json")["vues"])
press(0x11, 0x10, ord("1"))
press(0x24)
press(0x2E)
check("corbeille", until(lambda: len(os.listdir(photos)) == 30))

subprocess.run([exe, big], env=env, check=True)
time.sleep(2.5)
check("nouvel onglet dans la même fenêtre", title(f) and user.GetForegroundWindow() == f)
user.SetCursorPos(x + 420, y + 400)
weigh(p, "20 000 fichiers en défilement", lambda: user.mouse_event(0x0800, 0, 0, -120 & 0xFFFFFFFF, 0), 3)
press(0x11, 0x10, ord("3"))
weigh(p, "20 000 icônes en défilement", lambda: user.mouse_event(0x0800, 0, 0, -120 & 0xFFFFFFFF, 0), 3)
press(0x11, 0x10, ord("1"))
click(x + 420, y + 260, True)
for _ in range(2):
    press(0x26)
press(0x0D)
time.sleep(3)
check("options des applications en verre", bool(find("ShadeMenu")))
shot("5-options")
press(0x1B)
press(0x11, ord("N"))
time.sleep(1.5)
check("seconde fenêtre", user.GetForegroundWindow() != f and bool(find("ShadeFichiers")))

dock = find("ShadeDock", "Barre SHADE")
l, t, r, b = rect(dock)
click(l + 30, b - 25, True)
shot("6-reglages-barre")
press(0x28)
press(0x0D)
check("barre de Windows masquée", until(lambda: not bar()))
time.sleep(4)
check("place réservée", area()[3] < user.GetSystemMetrics(1) and area()[3] > start[3] - 120, area())
press(0x5B)
time.sleep(2.5)
menu = user.FindWindowW("ShadeDock", "Menu SHADE")
check("touche Windows", bool(user.IsWindowVisible(menu)))
for c in "NOTE":
    press(ord(c))
time.sleep(1)
shot("7-recherche")
press(0x0D)
check("application lancée", until(lambda: "Notepad" in title(user.GetForegroundWindow())))
user.ShowWindow(user.GetForegroundWindow(), 3)
time.sleep(2.5)
shot("8-agrandie")

c = read("reglages.json")
c["verre"] = c.get("verre", {}) | {"accent": "#17b8a6", "teinte": "#12332c"}
write("reglages.json", c)
time.sleep(7)
shot("9-couleurs")
weigh(p, "tout ouvert, au repos")

p.kill()
check("Windows rétablie après un arrêt brutal", until(bar) and until(lambda: area() == start), area())
pad.kill()
p = subprocess.Popen([exe], env=env)
until(lambda: find("ShadeDock", "Barre SHADE") and not bar())
time.sleep(3)
user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
at = time.perf_counter()
p.wait(20)
check("fermeture normale", until(bar) and until(lambda: area() == start), f"{time.perf_counter() - at:.1f} s, code {p.returncode}")
if faults:
    sys.exit("échecs : " + ", ".join(faults))
