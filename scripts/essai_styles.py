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
faults = []


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", "styles :", name, more, flush=True)
    if not ok:
        faults.append(name)


def modules():
    found = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
    def each(h, _):
        name = ctypes.create_unicode_buffer(32)
        user.GetClassNameW(ctypes.c_void_p(h), name, 32)
        if name.value == "ShadeModule" and user.IsWindowVisible(ctypes.c_void_p(h)):
            found.append(h)
        return True

    user.EnumWindows(each, None)
    return len(found)


def change(**d):
    with open(conf, encoding="utf-8") as f:
        now = json.load(f)
    with open(conf, "w", encoding="utf-8") as f:
        json.dump({**now, **d}, f)


user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
end = time.time() + 40
while (busy := any(q.info["name"] in ("shade.exe", "garde.exe") for q in psutil.process_iter(["name"]))) and time.time() < end:
    time.sleep(0.2)
check("rien d’ouvert avant de commencer", not busy)
with open(conf, "w", encoding="utf-8") as f:
    json.dump({"modules_actifs": True, "taille": 60, "meteo": {"ville": "Paris"}}, f)
p = subprocess.Popen([exe], env=os.environ | {"SHADE_REGLAGES": conf})
time.sleep(8)
front = user.FindWindowW("CASCADIA_HOSTING_WINDOW_CLASS", None)
user.ShowWindow(front, 6)
q = psutil.Process(p.pid)
for name, style, police, fond in (
    ("monolith", "monolith", "doto", None),
    ("monolith-sans-fond", "monolith", "doto", False),
    ("orbit", "orbit", "doto", None),
    ("filament", "filament", "dmsans", None),
    ("filament-avec-fond", "filament", "dmsans", True),
    ("capsule", "capsule", "dmsans", None),
    ("pellicule", "pellicule", "doto", None),
):
    change(style=style, police=police, fond=fond)
    time.sleep(8)
    check(f"{name}, tous les modules affichés", modules() == 9, modules())
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{name}.png"))
    q.cpu_percent()
    time.sleep(4)
    print(f"MESURE {name} : {q.memory_info().private / 2**20:.1f} Mo privés, {q.cpu_percent() / psutil.cpu_count():.2f} % du processeur")
change(style="monolith", police="doto", fond=None, bourse={"valeurs": ["EURUSD=X", "EURPLN=X", "^FCHI", "ZZZZ", "AIR.PA", "BTC-EUR"], "minutes": 10})
shown = ("clock", "disk", "system", "media", "weather", "network", "ip", "mic", "volume", "stocks")
change(modules=[{"module": m, "visible": True} for m in shown])
time.sleep(14)
ImageGrab.grab(all_screens=True).save(os.path.join(out, "bourse.png"))
check("bourse affichée", modules() == 10, modules())
for style in ("monolith", "orbit", "filament", "capsule", "pellicule"):
    change(style=style, modules=[{"module": m, "visible": m in ("moon", "buddy")} for m in (*shown, "moon", "buddy")], taille=130)
    time.sleep(4)
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"lune-{style}.png"))
    check(f"lune et ciel, {style}", modules() == 2, modules())
user.ShowWindow(front, 9)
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
