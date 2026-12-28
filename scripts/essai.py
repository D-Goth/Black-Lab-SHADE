import ctypes
import json
import os
import subprocess
import sys
import time

import psutil
from PIL import ImageGrab

exe, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
os.makedirs(out, exist_ok=True)
modules = ["clock", "disk", "system", "media", "weather", "network", "ip", "date", "rss", "stocks", "mic", "volume"]
base = {
    "taille": 60,
    "meteo": {"ville": "Paris"},
    "rss": {"flux": ["https://blog.rust-lang.org/feed.xml"]},
    "bourse": {"valeurs": ["^FCHI", "AIR.PA", "BTC-EUR"]},
    "modules": [{"module": m} for m in modules],
}
for style in ("monolith", "orbit"):
    path = os.path.join(out, f"{style}.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(base | {"style": style}, f)
    p = subprocess.Popen([exe], env=os.environ | {"SHADE_REGLAGES": path})
    time.sleep(20)
    if p.poll() is not None:
        sys.exit(f"{style} : arrêt inattendu, code {p.returncode}")
    q = psutil.Process(p.pid)
    m, c = q.memory_info(), q.cpu_percent(5)
    print(f"{style} : {m.private / 2**20:.1f} Mo privés, {m.rss / 2**20:.1f} Mo en mémoire, {c / psutil.cpu_count():.1f} % du processeur")
    if style == "monolith":
        for key, up in ((0x5B, 0), (0x44, 0), (0x44, 2), (0x5B, 2)):
            ctypes.windll.user32.keybd_event(key, 0, up, 0)
        time.sleep(4)
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{style}.png"))
    p.terminate()
    p.wait()
for e in psutil.process_iter(["name", "memory_info"]):
    if (e.info["name"] or "").lower() == "explorer.exe":
        print(f"explorer.exe : {e.info['memory_info'].private / 2**20:.1f} Mo privés")

user = ctypes.windll.user32
folder = os.path.join(out, "dossier")
big = os.path.join(out, "gros")
os.makedirs(os.path.join(folder, "Photos"), exist_ok=True)
os.makedirs(big, exist_ok=True)
for n in ("Rapport 2.pdf", "Rapport 10.pdf", "notes.md", "main.rs", "archive.zip", "été.txt", "漢字.txt"):
    with open(os.path.join(folder, n), "w", encoding="utf-8") as f:
        f.write("Une ligne de texte\n" * 40)
for i in range(20000):
    open(os.path.join(big, f"fichier_{i}.txt"), "w").close()
files = os.path.join(os.path.dirname(exe), "shade-fichiers.exe")
env = os.environ | {"SHADE_REGLAGES": os.path.join(out, "monolith.json")}


def press(*keys):
    for k in keys:
        user.keybd_event(k, 0, 0, 0)
    for k in reversed(keys):
        user.keybd_event(k, 0, 2, 0)
    time.sleep(0.4)


def shot(name):
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{name}.png"))


for n in range(2):
    at = time.perf_counter()
    p = subprocess.Popen([files, folder], env=env)
    while not (h := user.FindWindowW("ShadeFichiers", None)) or not user.IsWindowVisible(h):
        time.sleep(0.002)
        if p.poll() is not None:
            sys.exit("explorateur : arrêt inattendu")
    print(f"explorateur : fenêtre affichée en {(time.perf_counter() - at) * 1000:.0f} ms")
    if n == 0:
        time.sleep(2)
        p.terminate()
        p.wait()
time.sleep(2)
user.SetForegroundWindow(h)
press(0x11, 0x10, ord("N"))
for c in "ESSAI":
    press(ord(c))
press(0x0D)
time.sleep(2)
print("renommage :", os.path.isdir(os.path.join(folder, "essai")))
time.sleep(1)
press(ord("N"))
press(0x11, ord("C"))
time.sleep(1)
press(ord("P"))
press(0x0D)
time.sleep(1)
press(0x11, ord("V"))
time.sleep(3)
print("copie :", os.listdir(os.path.join(folder, "Photos")))
press(0x08)
time.sleep(1)
press(ord("M"))
time.sleep(1)
shot("fichiers")
press(0x2E)
time.sleep(3)
print("corbeille :", not os.path.exists(os.path.join(folder, "main.rs")))
subprocess.run([files, big], env={k: v for k, v in env.items() if k != "SHADE_REGLAGES"}, check=True)
time.sleep(2)
q = psutil.Process(p.pid)
q.cpu_percent()
for i in range(40):
    user.mouse_event(0x0800, 0, 0, -120 & 0xFFFFFFFF, 0)
    user.SetCursorPos(500, 400)
    time.sleep(0.05)
m = q.memory_info()
print(f"explorateur, 20 000 fichiers : {m.private / 2**20:.1f} Mo privés, {q.cpu_percent() / psutil.cpu_count():.1f} % du processeur en défilement")
shot("fichiers-gros")
press(0x5D)
time.sleep(1)
shot("fichiers-menu")
press(0x1B)
p.terminate()
