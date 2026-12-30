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
user.FindWindowW.restype = ctypes.c_void_p
os.makedirs(out, exist_ok=True)
env = os.environ | {"SHADE_REGLAGES": os.path.join(out, "reglages.json")}
faults = []


class Mode(ctypes.Structure):
    _fields_ = [("a", ctypes.c_wchar * 32), ("b", ctypes.c_ushort * 2), ("size", ctypes.c_ushort), ("extra", ctypes.c_ushort), ("fields", ctypes.c_ulong), ("c", ctypes.c_byte * 16), ("d", ctypes.c_short * 5), ("form", ctypes.c_wchar * 32), ("log", ctypes.c_ushort), ("bits", ctypes.c_ulong), ("w", ctypes.c_ulong), ("h", ctypes.c_ulong), ("e", ctypes.c_ulong * 10)]


for n in ("WWAHost.exe", "UserOOBEBroker.exe"):
    subprocess.run(["taskkill", "/F", "/IM", n], capture_output=True)
m = Mode(size=ctypes.sizeof(Mode), fields=0x180000, w=1600, h=1000)
for w, h in ((1600, 1000), (1600, 900), (1920, 1080), (1280, 1024)):
    m.w, m.h = w, h
    if user.ChangeDisplaySettingsW(ctypes.byref(m), 0) == 0:
        break
time.sleep(2)
print("MESURE écran", user.GetSystemMetrics(0), user.GetSystemMetrics(1))


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", "tâches :", name, more, flush=True)
    if not ok:
        faults.append(name)


def until(f, s=12):
    end = time.time() + s
    while time.time() < end and not f():
        time.sleep(0.05)
    return bool(f())


def find(cls, title=None):
    h = user.FindWindowW(cls, title)
    return h if h and user.IsWindowVisible(ctypes.c_void_p(h)) else 0


def rect(h):
    r = (ctypes.c_long * 4)()
    user.GetWindowRect(ctypes.c_void_p(h), r)
    return tuple(r)


def press(*keys):
    for k in keys:
        user.keybd_event(k, 0, 0, 0)
    for k in reversed(keys):
        user.keybd_event(k, 0, 2, 0)
    time.sleep(0.3)


def click(x, y, right=False):
    user.SetCursorPos(int(x), int(y))
    time.sleep(0.2)
    for f in (8, 16) if right else (2, 4):
        user.mouse_event(f, 0, 0, 0, 0)
        time.sleep(0.12)
    time.sleep(0.4)


def typed(t):
    for c in t.upper():
        press(ord(c))


def shot(n):
    ImageGrab.grab().save(os.path.join(out, f"T-{n}.png"))


def read():
    if not os.path.exists(os.path.join(out, "taches.json")):
        return {}
    with open(os.path.join(out, "taches.json"), encoding="utf-8") as f:
        return json.load(f)


def alive(pid):
    return psutil.pid_exists(pid) and psutil.Process(pid).status() != psutil.STATUS_ZOMBIE


past = os.path.join(out, "historique")
old = find("ShadeHote") or user.FindWindowW("ShadeHote", None)
if old:
    user.PostMessageW(ctypes.c_void_p(old), 0x10, 0, 0)
check("rien d’ouvert avant de commencer", until(lambda: not any(p.info["name"] in ("shade.exe", "garde.exe") for p in psutil.process_iter(["name"])), 40))
subprocess.Popen([exe, "--taches"], env=env)
time.sleep(3)
press(0x1B)
press(0x1B)
check("fenêtre ouverte", until(lambda: find("ShadeTaches"), 15))
time.sleep(5)
box = lambda: rect(find("ShadeTaches"))
page = lambda n: click(box()[0] + 100, box()[1] + 86 + n * 42)
shot("0-processus")
me = [p for p in psutil.process_iter(["name", "cmdline"]) if p.info["name"] == "shade.exe"][0]
me.cpu_percent()
time.sleep(5)
print(f"MESURE gestionnaire ouvert : {me.memory_info().private / 2**20:.1f} Mo privés, {me.cpu_percent() / psutil.cpu_count():.2f} % du processeur")

prey = subprocess.Popen(["ping.exe", "-n", "300", "127.0.0.1"], stdout=subprocess.DEVNULL)
time.sleep(1)
click(box()[0] + 260, box()[1] + 42)
press(0x11, ord("F"))
typed("ping")
time.sleep(1.8)
x, y, r, b = box()
click(x + 350, y + 70 + 124 + 50 + 34 + 17)
time.sleep(1)
shot("0-recherche")
press(0x2E)
check("fin de tâche : question", until(lambda: find("ShadeSaisie"), 5))
time.sleep(0.6)
shot("0-question")
check("fin de tâche : rien sans réponse", alive(prey.pid))
press(0x25)
press(0x0D)
check("fin de tâche : programme arrêté", until(lambda: prey.poll() is not None, 6), prey.poll())
press(0x1B)
time.sleep(1.5)
click(x + 350, y + 70 + 124 + 50 + 34 + 17, True)
check("menu d’un processus", until(lambda: find("ShadeMenu"), 3))
shot("0-menu")
press(0x1B)
check("menu refermé", until(lambda: not find("ShadeMenu"), 3))

page(1)
time.sleep(2.5)
shot("1-processeur")
for n, name in ((1, "memoire"), (2, "trois"), (3, "quatre"), (4, "cinq")):
    click(box()[0] + 330, box()[1] + 70 + n * 72 + 32)
    time.sleep(1.2)
    shot(f"1-{name}")
page(2)
time.sleep(3)
shot("2-demarrage")
page(3)
time.sleep(4)
typed("audio")
time.sleep(0.8)
click(box()[0] + 330, box()[1] + 70 + 42 + 17)
shot("3-services")
page(4)
time.sleep(4)
shot("4-connexions")
page(5)
time.sleep(1)
check("historique coupé au départ", not os.path.exists(past))
shot("5-coupe")
click(box()[2] - 18 - 60 + 21, box()[1] + 70 + 15 + 12)
check("historique activé", until(lambda: read().get("historique") is True, 4))
time.sleep(24)
click(box()[0] + 214 + 505, box()[1] + 151)
time.sleep(2)
shot("5-cinq-minutes")
click(box()[2] - 26, box()[1] + 400)
time.sleep(1)
shot("5-historique")
files = os.listdir(past) if os.path.isdir(past) else []
check("mesures enregistrées", files and os.path.getsize(os.path.join(past, files[0])) > 200, files)
page(6)
time.sleep(2)
shot("6-pc")
page(0)
time.sleep(1)
click(box()[0] + 1, box()[1] + 1)
press(0x11, 0x09)
time.sleep(0.6)
user.PostMessageW(ctypes.c_void_p(find("ShadeTaches")), 0x10, 0, 0)
check("fenêtre refermée", until(lambda: not find("ShadeTaches"), 6))
check("programme terminé", until(lambda: not me.is_running(), 12))
check("place retenue", (read().get("fenetre") or [0])[2:] != [], read())
data = open(os.path.join(past, files[0]), "rb").read() if files else b""
check("arrêt noté dans l’historique", len(data) > 8 and data[-8] == 4 and data[-3] == 1, data[-12:])
f = os.path.join(out, "plantage.txt")
check("aucun plantage", not os.path.exists(f), os.path.exists(f) and open(f, encoding="utf-8").read())
if faults:
    sys.exit("échecs : " + ", ".join(faults))
