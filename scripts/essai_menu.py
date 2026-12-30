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
user.WindowFromPoint.restype = ctypes.c_void_p
os.makedirs(out, exist_ok=True)
conf = os.path.join(out, "reglages.json")
faults = []
HOLD = """
import ctypes, sys, tkinter
u = ctypes.windll.user32
t = tkinter.Tk()
t.title("Essai verrou")
t.geometry("300x200+300+250")
def lock(_=None):
    print("verrou", u.LockSetForegroundWindow(1), flush=True)
t.bind("<Button-1>", lambda e: t.after(200, lock))
t.mainloop()
"""


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", "menu :", name, more, flush=True)
    if not ok:
        faults.append(name)


def find(cls, title=None):
    h = user.FindWindowW(cls, title)
    return h if h and user.IsWindowVisible(h) else 0


def click(x, y, right=False):
    user.SetCursorPos(x, y)
    time.sleep(0.3)
    a, b = (8, 16) if right else (2, 4)
    user.mouse_event(a, 0, 0, 0, 0)
    time.sleep(0.12)
    user.mouse_event(b, 0, 0, 0, 0)


def stays(s=2.5):
    time.sleep(0.25)
    seen, end = bool(find("ShadeMenu")), time.time() + s
    while time.time() < end:
        if not find("ShadeMenu"):
            return False
        time.sleep(0.03)
    return seen


def escape():
    user.keybd_event(0x1B, 0, 0, 0)
    time.sleep(0.05)
    user.keybd_event(0x1B, 0, 2, 0)
    time.sleep(0.5)


user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
end = time.time() + 40
while (busy := any(q.info["name"] in ("shade.exe", "garde.exe") for q in psutil.process_iter(["name"]))) and time.time() < end:
    time.sleep(0.2)
check("rien d’ouvert avant de commencer", not busy)
with open(conf, "w", encoding="utf-8") as f:
    json.dump({"modules_actifs": True, "taille": 60}, f)
p = subprocess.Popen([exe], env=os.environ | {"SHADE_REGLAGES": conf})
time.sleep(8)
r = (ctypes.c_long * 4)()
user.GetWindowRect(find("ShadeDock", "Barre SHADE"), r)
x, y = r[0] + 30, r[3] - 25
click(x, y, True)
check("clic droit sur la barre, le menu reste ouvert", stays())
ImageGrab.grab(all_screens=True).save(os.path.join(out, "menu.png"))
click(x, y, True)
check("second clic droit, le menu se rouvre", stays())
escape()
check("Échap le ferme", not find("ShadeMenu"))
q = subprocess.Popen([sys.executable, "-c", HOLD], stdout=subprocess.PIPE, text=True)
time.sleep(3)
click(450, 350)
print("MESURE", q.stdout.readline().strip())
lock = user.FindWindowW(None, "Essai verrou")
for turn in range(3):
    click(x, y, True)
    check(f"premier plan refusé par Windows, le menu reste ouvert ({turn + 1})", stays(), user.GetForegroundWindow() == lock)
    escape()
    check(f"Échap le ferme quand même ({turn + 1})", not find("ShadeMenu"))
click(x, y, True)
stays(0.8)
click(570, 350)
time.sleep(0.6)
check("un clic à côté le ferme", not find("ShadeMenu"))
q.kill()


def rect(h):
    v = (ctypes.c_long * 4)()
    user.GetWindowRect(h, v)
    return tuple(v)


def keys(*codes):
    for c in codes:
        user.keybd_event(c, 0, 0, 0)
        time.sleep(0.04)
        user.keybd_event(c, 0, 2, 0)
        time.sleep(0.12)


def police():
    time.sleep(0.8)
    with open(conf, encoding="utf-8") as f:
        return json.load(f).get("police")


def fonts():
    click(gx + 835, gy + 532)
    time.sleep(0.8)
    return find("ShadeMenu")


subprocess.run([exe, "--reglages"], env=os.environ | {"SHADE_REGLAGES": conf})
time.sleep(3)
gx, gy, *_ = rect(find("ShadeReglages"))
check("liste des polices ouverte", bool(fonts()))
keys(*b"COU")
ImageGrab.grab(all_screens=True).save(os.path.join(out, "polices-saisie.png"))
keys(0x0D)
check("police trouvée en tapant", police() == "Courier New", police())
fonts()
ImageGrab.grab(all_screens=True).save(os.path.join(out, "polices-reprise.png"))
keys(0x28, 0x26, 0x0D)
check("la liste reprend au choix actuel", police() == "Courier New", police())
l, t, r2, b = rect(fonts())
user.SetCursorPos(r2 - 9, (t + b) // 2)
time.sleep(0.2)
user.mouse_event(2, 0, 0, 0, 0)
for i in range(20):
    user.SetCursorPos(r2 - 9, (t + b) // 2 + (b - t) * i // 38)
    time.sleep(0.03)
user.SetCursorPos(r2 + 60, b - 4)
time.sleep(0.4)
check("ascenseur tiré, la liste reste ouverte", bool(find("ShadeMenu")))
user.mouse_event(4, 0, 0, 0, 0)
time.sleep(0.4)
ImageGrab.grab(all_screens=True).save(os.path.join(out, "polices-bas.png"))
click((l + r2) // 2 - 30, b - 22)
check("dernière police choisie", (police() or "")[:1].upper() > "S", police())
user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
f = os.path.join(out, "plantage.txt")
check("aucun plantage", not os.path.exists(f))
try:
    p.wait(12)
except subprocess.TimeoutExpired:
    p.kill()
    check("programme terminé", False)
if faults:
    sys.exit("échecs : " + ", ".join(faults))
