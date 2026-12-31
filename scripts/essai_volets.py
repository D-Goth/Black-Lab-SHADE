import ctypes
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
env = os.environ | {"SHADE_REGLAGES": conf}
faults = []


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", "volets :", name, more if not ok else "", flush=True)
    if not ok:
        faults.append(name)


def until(f, s=8):
    end = time.time() + s
    while time.time() < end:
        if v := f():
            return v
        time.sleep(0.1)
    return f()


def press(*codes):
    for c in codes:
        user.keybd_event(c, 0, 1 if c in (0x24, 0x23, 0x25, 0x26, 0x27, 0x28, 0x2E, 0x5D) else 0, 0)
        time.sleep(0.03)
    for c in reversed(codes):
        user.keybd_event(c, 0, 3 if c in (0x24, 0x23, 0x25, 0x26, 0x27, 0x28, 0x2E, 0x5D) else 2, 0)
    time.sleep(0.35)


def rect():
    v = (ctypes.c_long * 4)()
    user.GetWindowRect(win(), v)
    return tuple(v)


def win():
    return user.FindWindowW("ShadeFichiers", None)


def title():
    b = ctypes.create_unicode_buffer(300)
    user.GetWindowTextW(win(), b, 300)
    return b.value


def shot(n):
    time.sleep(0.5)
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{n}.png"))


def click(x, y, right=False, times=1):
    user.SetCursorPos(x, y)
    time.sleep(0.25)
    a, b = (8, 16) if right else (2, 4)
    for _ in range(times):
        user.mouse_event(a, 0, 0, 0, 0)
        time.sleep(0.05)
        user.mouse_event(b, 0, 0, 0, 0)
        time.sleep(0.05)
    time.sleep(0.5)


def drag(a, b):
    user.SetCursorPos(*a)
    time.sleep(0.3)
    user.mouse_event(2, 0, 0, 0, 0)
    for i in range(1, 31):
        user.SetCursorPos(a[0] + (b[0] - a[0]) * i // 30, a[1] + (b[1] - a[1]) * i // 30)
        time.sleep(0.03)
    time.sleep(0.6)
    user.mouse_event(4, 0, 0, 0, 0)
    time.sleep(1)


def prefs():
    with open(os.path.join(out, "fichiers.json"), encoding="utf-8") as f:
        return json.load(f)


def write(p, t):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8") as f:
        f.write(t)


def letters(t):
    for c in t.upper():
        press(ord(c))


user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
end = time.time() + 40
while (busy := any(q.info["name"] in ("shade.exe", "garde.exe") for q in psutil.process_iter(["name"]))) and time.time() < end:
    time.sleep(0.2)
check("rien d’ouvert avant de commencer", not busy)
base = os.path.join(out, "dossier")
src = os.path.join(out, "source")
for i in range(3):
    write(os.path.join(src, "Été", f"note {i}.txt"), f"texte {i} " * 2000)
write(os.path.join(src, "Été", "sous", "漢字.txt"), "bonjour")
write(os.path.join(src, "racine.txt"), "racine")
with open(os.path.join(out, "gros.bin"), "wb") as f:
    f.write(bytes(90 << 20))
write(os.path.join(base, "cible", "vide.txt"), "")
for n in ("album.zip", "bloc.7z", "disque.tar"):
    subprocess.run(["7z", "a", "-bso0", os.path.join(base, n), "Été", "racine.txt"], cwd=src, check=True)
subprocess.run(["7z", "a", "-bso0", "-psecret", os.path.join(base, "secret.zip"), "racine.txt"], cwd=src, check=True)
subprocess.run(["7z", "a", "-bso0", os.path.join(base, "volume.zip"), "gros.bin"], cwd=out, check=True)
write(os.path.join(base, "zoé.txt"), "zoé")
with open(os.path.join(base, "album.zip:Zone.Identifier"), "w") as f:
    f.write("[ZoneTransfer]\nZoneId=3\n")
with open(conf, "w", encoding="utf-8") as f:
    json.dump({"modules_actifs": False}, f)
p = subprocess.Popen([exe, base], env=env)
until(win, 15)
time.sleep(2)
user.SetForegroundWindow(win())
press(0x24)
for name, key in (("album.zip", "A"), ("bloc.7z", "B"), ("disque.tar", "D")):
    letters(key)
    press(0x0D)
    check(f"{name} s’ouvre comme un dossier", until(lambda: title() == name), title())
    time.sleep(0.6)
    if name == "album.zip":
        x0, y0, *_ = rect()
        click(x0 + 45, y0 + 106)
        menu = user.FindWindowW("ShadeMenu", None)
        v = (ctypes.c_long * 4)()
        user.GetWindowRect(menu, v)
        shot("archive-menu-extraire")
        check("menu Extraire dans la fenêtre", bool(menu) and v[0] >= x0, (x0, tuple(v)))
        press(0x1B)
        shot("archive-racine")
    press(0x24)
    press(0x0D)
    check(f"{name} : entrer dans un dossier avec accents", until(lambda: title() == "Été"), title())
    if name == "bloc.7z":
        shot("archive-7z")
    press(0x08)
    press(0x08)
    check(f"{name} : retour au dossier", until(lambda: title() == "dossier"), title())
    time.sleep(1.2)
press(0x72)
check("double volet ouvert", until(lambda: title() == "dossier  |  dossier" and prefs()["double"]), title())
time.sleep(1)
shot("double")
letters("A")
press(0x0D)
check("archive à gauche, dossier à droite", until(lambda: title() == "album.zip  |  dossier"), title())
time.sleep(1)
press(0x24)
press(0x76)
got = os.path.join(base, "Été")
check("F7 extrait la sélection dans l’autre volet", until(lambda: os.path.exists(os.path.join(got, "sous", "漢字.txt"))), os.listdir(base))
check("marque « vient d’Internet » recopiée", until(lambda: os.path.exists(os.path.join(got, "note 1.txt:Zone.Identifier"))))
time.sleep(1.5)
shot("double-archive")
press(0x0D)
until(lambda: title().startswith("Été"))
time.sleep(0.8)
letters("N")
press(0x11, 0x43)
time.sleep(1.5)
clip = subprocess.run(["powershell", "-NoProfile", "-Command", "(Get-Clipboard -Format FileDropList).FullName"], capture_output=True, text=True).stdout.strip()
check("Ctrl+C dans une archive", os.path.isfile(clip) and open(clip, encoding="utf-8").read(5) == "texte", clip)
user.SetForegroundWindow(win())
press(0x0D)
check("Entrée ouvre le fichier", until(lambda: any("note" in (q.info["name"] or "").lower() for q in psutil.process_iter(["name"])), 12))
time.sleep(1.5)
shot("fichier-ouvert")
for q in psutil.process_iter(["name"]):
    if "notepad" in (q.info["name"] or "").lower():
        q.kill()
time.sleep(0.8)
user.SetForegroundWindow(win())
time.sleep(0.5)
press(0x09)
press(0x24)
x0, y0, x1, y1 = rect()
wide = x1 - x0
left, right = x0 + 206 + (wide - 206) // 4, x0 + 206 + (wide - 206) * 3 // 4
row = lambda n: y0 + 42 + 46 + 40 + 34 + 30 + 16 + 32 * n
press(0x24)
press(0x0D)
check("Tab passe à droite", until(lambda: title() == "Été  |  cible"), title())
time.sleep(1)
click(left, row(1))
drag((left, row(1)), (right, row(6)))
there = os.path.join(base, "cible")
check("glisser depuis l’archive vers l’autre volet", until(lambda: any(n.startswith("note") for n in os.listdir(there))), os.listdir(there))
shot("glisser-archive")
press(0x08)
press(0x08)
check("clic à gauche : volet gauche actif", until(lambda: title() == "dossier  |  cible"), title())
time.sleep(1.2)
letters("Z")
press(0x77)
check("F8 déplace vers l’autre volet", until(lambda: os.path.exists(os.path.join(there, "zoé.txt")) and not os.path.exists(os.path.join(base, "zoé.txt"))), os.listdir(base))
time.sleep(1.5)
click(right, row(1))
names = sorted(os.listdir(there))
drag((right, row(1)), (left, row(9)))
check("glisser entre les volets", until(lambda: len(os.listdir(there)) == len(names) - 1), os.listdir(there))
time.sleep(1)
click(left, row(3), True)
shot("menu-double")
press(0x1B)
mid = x0 + 206 + (wide - 206) // 2
drag((mid, y0 + 400), (mid + 120, y0 + 400))
click(right, row(0))
press(0x09)
check("séparation déplacée à la souris", prefs()["partage"] > 0.55, prefs()["partage"])
shot("partage")
click(left, row(0))
letters("VO")
press(0x0D)
until(lambda: title().startswith("volume.zip"))
time.sleep(1)
drag((left, row(0)), (right, row(8)))
check("grosse sélection glissée vers l’autre volet", until(lambda: os.path.exists(os.path.join(there, "gros.bin")) and os.path.getsize(os.path.join(there, "gros.bin")) == 90 << 20), title())
press(0x08)
until(lambda: title().startswith("dossier"))
time.sleep(1)
letters("S")
press(0x0D)
until(lambda: title().startswith("secret.zip"))
time.sleep(1)
press(0x24)
press(0x76)
check("archive protégée : mot de passe demandé", bool(until(lambda: user.FindWindowW("ShadeSaisie", None))))
letters("NON")
shot("mot-de-passe")
press(0x0D)
time.sleep(1)
check("mauvais mot de passe : nouvelle demande", bool(until(lambda: user.FindWindowW("ShadeSaisie", None))) and not os.path.exists(os.path.join(there, "racine.txt")))
letters("SECRET")
press(0x0D)
check("bon mot de passe : extrait", until(lambda: os.path.exists(os.path.join(there, "racine.txt"))), os.listdir(there))
time.sleep(1)
press(0x11, 0x46)
letters("RAC")
press(0x0D)
time.sleep(1)
shot("recherche-archive")
press(0x1B)
press(0x72)
check("un seul volet", until(lambda: "|" not in title() and not prefs()["double"]), title())
cpu = psutil.Process(p.pid)
cpu.cpu_percent()
time.sleep(3)
print(f"MESURE double volet : {cpu.memory_info().private / 2**20:.1f} Mo privés, {cpu.cpu_percent() / psutil.cpu_count():.2f} % du processeur au repos")
user.PostMessageW(win(), 0x10, 0, 0)
time.sleep(1)
user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
f = os.path.join(out, "plantage.txt")
check("aucun plantage", not os.path.exists(f), os.path.exists(f) and open(f, encoding="utf-8").read())
try:
    p.wait(12)
except subprocess.TimeoutExpired:
    p.kill()
    check("programme terminé", False)
if faults:
    sys.exit("échecs : " + ", ".join(faults))
