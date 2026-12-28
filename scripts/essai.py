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
