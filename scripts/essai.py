import ctypes
import ctypes.wintypes
import http.server
import json
import os
import shutil
import subprocess
import sys
import threading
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
claude = os.path.join(out, "claude")
env = os.environ | {"SHADE_REGLAGES": os.path.join(home, "reglages.json"), "CLAUDE_CONFIG_DIR": claude}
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


def journal():
    f = os.path.join(home, "plantage.txt")
    return open(f, encoding="utf-8").read() if os.path.exists(f) else ""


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
        time.sleep(0.12)
    time.sleep(0.4)


def shot(name):
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{name}.png"))


def find(cls, title=None):
    h = user.FindWindowW(cls, title)
    return h if h and user.IsWindowVisible(h) else 0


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


def area():
    r = (ctypes.c_long * 4)()
    user.SystemParametersInfoW(0x30, 0, r, 0)
    return tuple(r)


def rect(h):
    r = (ctypes.c_long * 4)()
    user.GetWindowRect(h, r)
    return tuple(r)


def owner(h):
    pid = ctypes.c_ulong()
    user.GetWindowThreadProcessId(h, ctypes.byref(pid))
    try:
        return psutil.Process(pid.value).name().lower()
    except psutil.Error:
        return ""


def bar():
    h = 0
    while h := user.FindWindowExW(None, h, "Shell_TrayWnd", None):
        if owner(h) == "explorer.exe":
            return bool(user.IsWindowVisible(h))
    return False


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


ICON = '''
import ctypes, sys
from ctypes import wintypes as w
u, k, sh = ctypes.windll.user32, ctypes.windll.kernel32, ctypes.windll.shell32
P = ctypes.WINFUNCTYPE(ctypes.c_ssize_t, w.HWND, w.UINT, w.WPARAM, w.LPARAM)
u.DefWindowProcW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.DefWindowProcW.restype = ctypes.c_ssize_t
u.LoadIconW.restype = w.HICON
u.LoadIconW.argtypes = [w.HINSTANCE, ctypes.c_void_p]
class C(ctypes.Structure):
    _fields_ = [("s", w.UINT), ("p", P), ("a", ctypes.c_int), ("b", ctypes.c_int), ("i", w.HINSTANCE), ("h", w.HICON), ("c", w.HANDLE), ("g", w.HBRUSH), ("m", w.LPCWSTR), ("n", w.LPCWSTR)]
class N(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("hwnd", w.HWND), ("uid", w.UINT), ("flags", w.UINT), ("msg", w.UINT), ("icon", w.HICON), ("tip", w.WCHAR * 128), ("state", w.DWORD), ("mask", w.DWORD), ("info", w.WCHAR * 256), ("ver", w.UINT), ("title", w.WCHAR * 64), ("iflags", w.DWORD), ("guid", ctypes.c_byte * 16), ("bicon", w.HICON)]
def proc(h, m, a, b):
    if m == 0x8001:
        with open(sys.argv[2], "a") as f:
            f.write(f"{b & 0xFFFF:x} ")
    return u.DefWindowProcW(h, m, a, b)
keep = P(proc)
c = C(p=keep, n="EssaiIcone")
u.RegisterClassW(ctypes.byref(c))
u.CreateWindowExW.restype = w.HWND
h = u.CreateWindowExW(0, "EssaiIcone", "essai", 0, 0, 0, 0, 0, None, None, None, None)
d = N(cb=ctypes.sizeof(N), hwnd=h, uid=3, flags=7, msg=0x8001, icon=u.LoadIconW(None, 32516 + int(sys.argv[1])), tip="Essai " + sys.argv[1])
sh.Shell_NotifyIconW(0, ctypes.byref(d))
d.ver = 4
sh.Shell_NotifyIconW(4, ctypes.byref(d))
m = w.MSG()
while u.GetMessageW(ctypes.byref(m), None, 0, 0) > 0:
    u.DispatchMessageW(ctypes.byref(m))
'''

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

click(x + 25, y + 107)
press(ord("D"))
press(0x0D)
for c in "BARRE":
    press(ord(c))
press(0x0D)
check("barre d’actions : nouveau dossier", until(lambda: os.path.isdir(os.path.join(folder, "barre")), 6))
time.sleep(1.2)
press(0x5D)
for c in "AAA"[:1]:
    press(ord(c))
press(0x0D)
check("ajouter aux favoris", until(lambda: any(v.endswith("barre") for v in read("fichiers.json").get("favoris", [])), 4), read("fichiers.json").get("favoris"))
time.sleep(0.5)
shot("2c-favoris")


def menus():
    h, v = 0, []
    while h := user.FindWindowExW(None, h, "ShadeMenu", None):
        if user.IsWindowVisible(h):
            v.append(rect(h))
    return sorted(v)


def glide(a, b, n=40):
    for i in range(n + 1):
        user.SetCursorPos(a[0] + (b[0] - a[0]) * i // n, a[1] + (b[1] - a[1]) * i // n)
        time.sleep(0.008)


def sort_by(row):
    """Menu des réglages, « Trier par », puis une ligne, en diagonale."""
    x1 = rect(find("ShadeFichiers"))[2]
    click(x1 - 27, y + 65)
    time.sleep(0.3)
    m = menus()[0]
    a = (m[0] + 90, m[1] + 6 + 48)
    user.SetCursorPos(*a)
    time.sleep(0.5)
    two = [v for v in menus() if v != m]
    if not two:
        return
    b = (two[0][0] + 70, two[0][1] + 6 + 32 * row + 16)
    glide(a, b)
    shot(f"2d-tri-{row}")
    click(*b)
    time.sleep(0.4)


def sorts():
    c = read("fichiers.json")
    return [c["tri"], c["decroissant"], list(c["tris"].values())]


sort_by(1)
check("trier par date, dans ce dossier seulement", until(lambda: sorts() == ["nom", False, [["date", True]]], 4), sorts())
sort_by(0)
check("trier par nom, de A à Z", until(lambda: sorts() == ["nom", False, []], 4), sorts())


def accent(row, slow=True):
    """Réglages, « Apparence », « Accent », puis une couleur, à la souris."""
    x1 = rect(find("ShadeFichiers"))[2]
    click(x1 - 27, y + 65)
    time.sleep(0.3)
    m = menus()[0]
    at, seen = (m[0] + 90, m[1] + 223), [m]
    user.SetCursorPos(*at)
    for r2 in (0, row):
        time.sleep(0.5)
        new = [v for v in menus() if v not in seen]
        if not new:
            return
        seen += new
        to = (new[0][0] + 70, new[0][1] + 6 + 32 * r2 + 16)
        if slow:
            glide(at, to)
        at = to
        user.SetCursorPos(*at)
    shot(f"2f-accent-{row}")
    click(*at)
    time.sleep(1.5)


accent(6)
check("accent bleu à la souris", read("reglages.json").get("verre", {}).get("accent") == "#3fa9ff", read("reglages.json").get("verre"))
shot("2f-accent-bleu")
accent(4, False)
check("accent vert à la souris", read("reglages.json").get("verre", {}).get("accent") == "#2fd08a", read("reglages.json").get("verre"))
shot("2f-accent-vert")
accent(0)
favs = [os.path.join(folder, "barre"), photos, big]
c = read("fichiers.json") | {"favoris": favs}
write("fichiers.json", c)
c = read("reglages.json") if os.path.exists(os.path.join(home, "reglages.json")) else {}
write("reglages.json", c)
time.sleep(6.5)
user.SetCursorPos(x + 60, y + 455)
time.sleep(0.2)
user.mouse_event(2, 0, 0, 0, 0)
glide((x + 60, y + 455), (x + 70, y + 542))
shot("2e-favori-glisse")
user.mouse_event(4, 0, 0, 0, 0)
time.sleep(0.6)
now = read("fichiers.json")["favoris"]
check("réordonner les favoris", now == [favs[1], favs[2], favs[0]], now)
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
press(0x11, ord("V"))
check("copie : question en cas de conflit", until(lambda: bool(find("ShadeTransfert")), 6))
time.sleep(0.5)
shot("5a-copie-conflit")
h = find("ShadeTransfert")
if h:
    a, b2, c2, d2 = rect(h)
    im = ImageGrab.grab((a, d2 - 24, c2, d2 - 22)).convert("RGB")
    red = [i for i in range(c2 - a) if im.getpixel((i, 0))[0] > 120 and im.getpixel((i, 0))[1] < 80]
    if red:
        click(a + red[len(red) // 2], d2 - 23)
twin = os.path.join(photos, "notes (2).md")
check("copie : garder les deux", until(lambda: os.path.exists(twin), 5), os.listdir(photos)[:4])
check("copie : fenêtre refermée", until(lambda: not find("ShadeTransfert"), 5))
if os.path.exists(twin):
    os.remove(twin)
time.sleep(1)
junk = os.path.join(photos, "zeffacer.txt")
with open(junk, "w") as t2:
    t2.write("x")
time.sleep(1.5)
press(ord("Z"))
press(0x10, 0x2E)
check("suppression définitive : question", until(lambda: bool(find("ShadeSaisie")), 4))
shot("6b-suppression")
press(0x0D)
time.sleep(1)
check("suppression définitive : annulée d’office", os.path.exists(junk) and not find("ShadeSaisie"))
press(0x10, 0x2E)
until(lambda: bool(find("ShadeSaisie")), 4)
press(0x25)
press(0x0D)
check("suppression définitive : faite", until(lambda: not os.path.exists(junk), 6))
if os.path.exists(junk):
    os.remove(junk)
time.sleep(1)
for n, v in enumerate(("details", "liste", "icones", "tuiles", "galerie")):
    press(0x11, 0x10, ord(str(n + 1)))
    time.sleep(2.5)
    shot(f"4-vue-{v}")
    weigh(p, f"vue {v}", seconds=1)
check("vue gardée pour ce dossier", "galerie" in read("fichiers.json")["vues"].values(), read("fichiers.json")["vues"])
click(x + 60, y + 146)
time.sleep(1)
shot("4b-ce-pc-depart")
for n, v in enumerate(("details", "liste", "icones", "tuiles", "galerie")):
    press(0x11, 0x10, ord(str(n + 1)))
    press(0x24)
    time.sleep(1)
    shot(f"4b-ce-pc-{v}")
    check(f"« Ce PC » en {v}", read("fichiers.json")["vues"].get("") == v, read("fichiers.json")["vues"])
press(0x12, 0x25)
time.sleep(1)


def address(t):
    press(0x11, ord("L"))
    for c in t:
        press(0xDC if c == "\\" else 0xBD if c == "-" else ord(c.upper()))
    press(0x0D)


subprocess.run(f'net share SHADE-essai="{folder}" /grant:Everyone,FULL', shell=True)
subprocess.run(f'net share SHADE-ferme="{big}" /grant:Guest,READ', shell=True)
junk = os.path.join(photos, "zjeter.txt")
with open(junk, "w") as t2:
    t2.write("jeter")
time.sleep(1.5)
press(ord("Z"))
press(0x2E)
check("corbeille : élément jeté", until(lambda: not os.path.exists(junk), 10))
press(0x11, ord("T"))
time.sleep(1)
address("corbeille")
time.sleep(2)
check("corbeille : page ouverte", title(f) == "Corbeille", title(f))
press(ord("Z"))
time.sleep(1)
shot("6c-corbeille")
press(0x5D)
time.sleep(0.5)
shot("6d-corbeille-menu")
press(ord("R"))
press(0x0D)
check("corbeille : restaurer", until(lambda: os.path.exists(junk) and open(junk).read() == "jeter", 8))
time.sleep(1)
shot("6e-corbeille-apres")
press(0x11, ord("W"))
time.sleep(1)
if os.path.exists(junk):
    os.remove(junk)
subprocess.run([exe, out], env=env, check=True)
time.sleep(2)
press(ord("G"))
press(0x11, ord("C"))
heap = os.path.join(folder, "barre")
subprocess.run([exe, heap], env=env, check=True)
time.sleep(2)
t0 = time.time()
press(0x11, ord("V"))
if until(lambda: bool(find("ShadeTransfert")), 3):
    time.sleep(1)
    shot("5b-copie-en-cours")
want = len(os.listdir(big))
there = lambda: len(os.listdir(os.path.join(heap, "gros"))) if os.path.isdir(os.path.join(heap, "gros")) else 0
check("copie : dossier de nombreux fichiers", until(lambda: there() == want, 90), f"{there()} / {want}, {time.time() - t0:.1f} s")
check("copie : fin", until(lambda: not find("ShadeTransfert"), 10))
press(0x11, ord("W"))
time.sleep(0.5)
press(0x11, ord("W"))
time.sleep(0.5)
shutil.rmtree(os.path.join(heap, "gros"), ignore_errors=True)
time.sleep(1)
press(0x11, ord("T"))
time.sleep(1)
address("\\\\localhost")
check("réseau : partages d’une machine", until(lambda: "localhost" in read("fichiers.json").get("machines", []), 15), read("fichiers.json").get("machines"))
time.sleep(1)
shot("4c-reseau-machine")
press(0x24)
press(0x0D)
time.sleep(3)
shot("4c-reseau-partage")
check("réseau : partage ouvert", "essai" in title(f).lower(), title(f))
press(0x12, 0x26)
time.sleep(2)
check("réseau : retour à la machine", title(f).lower().startswith("localhost"), title(f))
press(0x24)
press(0x0D)
time.sleep(2)
user.SetCursorPos(x + 400, y + 400)
for d2 in (120, -120):
    user.keybd_event(0x11, 0, 0, 0)
    for _ in range(9):
        user.mouse_event(0x800, 0, 0, d2, 0)
        time.sleep(0.08)
    user.keybd_event(0x11, 0, 2, 0)
    time.sleep(0.6)
    if d2 > 0:
        shot("4d-grand-texte")
press(ord("N"))
press(0x11, ord("C"))
press(0x12, 0x26)
time.sleep(2)
press(0x24)
press(0x5D)
time.sleep(0.5)
shot("4d-coller-partage")
press(ord("C"))
press(0x0D)
check("lecteur réseau : fenêtre", until(lambda: bool(find("ShadeSaisie")), 4))
shot("6a-lecteur-reseau")
press(0x0D)
check("lecteur réseau : connecté", until(lambda: "localhost" in subprocess.run("net use", shell=True, capture_output=True, text=True).stdout.lower(), 15))
check("lecteur réseau : fenêtre refermée", not find("ShadeSaisie"))
subprocess.run("net use * /delete /y", shell=True)
time.sleep(2)
press(0x11, ord("W"))
time.sleep(1)
press(0x11, ord("T"))
time.sleep(1)
address("\\\\localhost")
time.sleep(3)
press(0x24)
press(0x5D)
time.sleep(0.5)
press(ord("C"))
press(ord("C"))
press(0x0D)
twin = os.path.join(folder, "notes - Copie.md")
time.sleep(2)
shot("4d-colle")
check("coller dans un partage", until(lambda: os.path.exists(twin), 8), os.listdir(folder)[:9])
if os.path.exists(twin):
    os.remove(twin)
press(0x24)
press(0x28)
press(0x0D)
time.sleep(3)
shot("4c-reseau-ferme")
address("\\\\inconnue")
t0 = time.time()
press(0x74)
check("réseau : fenêtre libre pendant l’attente", time.time() - t0 < 1 and user.SendMessageTimeoutW(f, 0, 0, 0, 2, 1000, None))
time.sleep(12)
shot("4c-reseau-inconnue")
address("\\\\")
time.sleep(12)
shot("4c-reseau-local")
press(0x11, ord("W"))
time.sleep(1)
press(0x11, 0x10, ord("1"))
press(0x24)
press(0x2E)
check("corbeille", until(lambda: len(os.listdir(photos)) == 30))

press(0x08)
time.sleep(1.5)


def menu(letters):
    press(0x5D)
    time.sleep(0.4)
    for c in letters:
        press(ord(c))
    press(0x0D)


zips = os.path.join(out, "archives")
os.makedirs(os.path.join(zips, "Album"))
for i in range(4):
    with open(os.path.join(zips, "Album", f"note {i}.txt"), "w") as f2:
        f2.write("texte " * 100000)
with open(os.path.join(zips, "Album", "note 0.txt:Zone.Identifier"), "w") as f2:
    f2.write("[ZoneTransfer]\nZoneId=3\n")
subprocess.run(["7z", "a", "-bso0", os.path.join(zips, "Sept.7z"), os.path.join(zips, "Album")], check=True)
one = os.path.join(out, "image")
os.makedirs(one)
Image.new("RGB", (900, 600), (30, 120, 90)).save(os.path.join(one, "fond.jpg"))
subprocess.run([exe, one], env=env, check=True)
time.sleep(2)
press(0x24)
press(0x5D)
time.sleep(0.4)
shot("2b-menu-image")
press(0x1B)
wall = ctypes.create_unicode_buffer(400)


def paper():
    user.SystemParametersInfoW(0x73, 400, wall, 0)
    return wall.value


old = paper()
menu("D")
check("fond d’écran", until(lambda: paper() != old), paper())
time.sleep(1)
user.SystemParametersInfoW(20, 0, old, 3)
subprocess.run([exe, zips], env=env, check=True)
time.sleep(2)
press(0x24)
menu("CCCCC")
zp = os.path.join(zips, "Album.zip")
check("compresser", until(lambda: os.path.exists(zp)), os.listdir(zips))
with open(zp + ":Zone.Identifier", "w") as f2:
    f2.write("[ZoneTransfer]\nZoneId=3\n")
time.sleep(1.5)
shot("4b-archive")
press(0x5D)
shot("4c-menu-archive")
press(0x1B)
menu("E")
again = os.path.join(zips, "Album (2)")
check("extraire ici, sans rien écraser", until(lambda: len(os.listdir(again)) == 4 if os.path.isdir(again) else False), os.listdir(zips))
time.sleep(0.5)
check("origine Internet gardée", until(lambda: os.path.exists(os.path.join(again, "note 3.txt:Zone.Identifier")), 5))
time.sleep(1.2)
press(ord("S"))
time.sleep(0.5)
menu("EE")
check("extraire un 7z dans son dossier", until(lambda: os.path.exists(os.path.join(zips, "Sept", "Album", "note 3.txt")), 20), os.listdir(zips))
press(0x11, ord("W"))
time.sleep(1)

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
check("options des applications en verre", until(lambda: find("ShadeMenu"), 12))
time.sleep(0.5)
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
press(0x28)
press(0x0D)
check("barre de Windows masquée", until(lambda: not bar()))
time.sleep(4)
check("place réservée", area()[3] < user.GetSystemMetrics(1) and area()[3] > start[3] - 120, area())
with open(os.path.join(out, "icone.py"), "w", encoding="utf-8") as f:
    f.write(ICON)
icons = [subprocess.Popen([sys.executable, os.path.join(out, "icone.py"), str(i), os.path.join(out, f"icone-{i}.txt")]) for i in range(2)]
time.sleep(4)
l, t, r, b = rect(dock)
user.SetCursorPos(l + 30, t - 200)
time.sleep(1)
shot("7a-notification")
user.SetCursorPos(l + 78, b - 25)
time.sleep(1.5)
shot("7b-miniatures")
check("miniatures au survol", bool(find("ShadeDock", "Aperçus SHADE")))
user.SetCursorPos(l + 30, t - 300)
time.sleep(1.2)
check("miniatures refermées", not find("ShadeDock", "Aperçus SHADE"))
click(l + 78, b - 25, right=True)
seen4 = lambda: find("ShadeDock", "Aperçus SHADE")
check("miniatures au-dessus du menu", until(lambda: seen4() and menus(), 4) and rect(seen4())[3] <= menus()[0][1], (seen4() and rect(seen4()), menus()))
user.SetCursorPos(l + 78, menus()[0][1] + 40)
time.sleep(0.9)
shot("F-miniatures-menu")
check("miniatures gardées dans le menu", bool(seen4() and menus()))
press(0x1B)
user.SetCursorPos(l + 30, t - 300)
time.sleep(1)
check("menu et miniatures refermés", not seen4() and not menus())
press(0x5B)
time.sleep(2.5)
menu = user.FindWindowW("ShadeDock", "Menu SHADE")
check("touche Windows", bool(user.IsWindowVisible(menu)))
mx, my, *_ = rect(menu)
for n in range(2):
    click(mx + 120, my + 66 + n * 132 + 22, True)
    press(ord("A"))
    press(0x0D)
    time.sleep(0.4)
check("menu : favoris", until(lambda: len(read("dock.json").get("favoris", [])) == 2, 3), read("dock.json").get("favoris"))
time.sleep(1)
shot("7-favoris")
for c in "NOTE":
    press(ord(c))
time.sleep(1)
shot("7-recherche")
press(0x0D)
check("application lancée", until(lambda: "Notepad" in title(user.GetForegroundWindow())))
user.ShowWindow(user.GetForegroundWindow(), 3)
time.sleep(2.5)
shot("8-agrandie")

d = read("dock.json")
exes = os.path.basename(sys.executable).lower()
l, t, r, b = rect(dock)
user.SetCursorPos(l + 30, t - 200)
time.sleep(0.5)
click(r - 201, b - 25)
time.sleep(0.5)
shot("8b-autres-icones")
h = find("ShadeDock", "Icônes SHADE")
check("autres icônes", bool(h))

if h:
    x0, y0, x1, y1 = rect(h)
    for n in range(8):
        click(x0 + 28 + n % 5 * 40, y0 + 28 + n // 5 * 40, True)
        if not find("ShadeDock", "Icônes SHADE"):
            press(0x1B)
            click(r - 201, b - 25)
got = [open(os.path.join(out, f"icone-{i}.txt")).read() if os.path.exists(os.path.join(out, f"icone-{i}.txt")) else "" for i in range(2)]
check("les applications reçoivent les clics", all("7b" in g for g in got), got)
[i.kill() for i in icons]
for n, dx in (("son", 134), ("reseau", 168), ("notifications", 61)):
    click(r - dx, b - 25)
    time.sleep(2.5)
    h = find("ShadeDock", "Centre SHADE")
    check(f"panneau {n}", bool(h and user.IsWindowVisible(h)))
    shot(f"8e-{n}")
    click(r - dx, b - 25)
    time.sleep(0.3)
    check(f"panneau {n} refermé", not user.IsWindowVisible(h))

os.makedirs(claude, exist_ok=True)
sett = os.path.join(claude, "settings.json")
own = {"model": "opus", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "moi"}]}]}}
with open(sett, "w") as f2:
    json.dump(own, f2)


def follow():
    user.SetCursorPos(l + 30, t - 200)
    time.sleep(0.5)
    click(r - 303, b - 25)
    time.sleep(0.4)
    press(ord("S"))
    press(0x0D)


def relay(d):
    line = json.load(open(sett))["statusLine"]["command"]
    bash = os.path.join(os.environ["ProgramFiles"], "Git", "bin", "bash.exe")
    return subprocess.run([bash, "-c", line], env=env, input=json.dumps(d).encode(), capture_output=True, timeout=20).stdout.decode()


follow()
until(lambda: "statusLine" in open(sett).read(), 5)
linked = json.load(open(sett))
check("suivi de Claude Code", "statusLine" in linked and len(linked["hooks"]["Stop"]) == 2 and linked["model"] == "opus", linked.get("statusLine"))
if "statusLine" in linked:
    now = int(time.time())
    said = relay({"session_id": "a", "rate_limits": {"five_hour": {"used_percentage": 38.4, "resets_at": now + 7800}, "seven_day": {"used_percentage": 81, "resets_at": now + 266000}}})
    check("ligne d’état", "38 %" in said and "81 %" in said, said)
    h2 = linked["hooks"]["PermissionRequest"][-1]["hooks"][0]
    t0 = time.time()
    r2 = subprocess.run([h2["command"], *h2["args"]], env=env, input=json.dumps({"session_id": "a", "hook_event_name": "PermissionRequest", "cwd": "C:\\dev\\projet"}).encode(), capture_output=True)
    check("événement sans réponse", r2.returncode == 0 and not r2.stdout, f"{(time.time() - t0) * 1000:.0f} ms")
    time.sleep(2)
    user.SetCursorPos(r - 303, b - 25)
    time.sleep(1)
    shot("8c-usage")
    click(r - 303, b - 25)
    time.sleep(0.5)
    shot("8d-usage-menu")
    press(0x1B)
c = read("reglages.json")
c["verre"] = c.get("verre", {}) | {"accent": "#17b8a6", "teinte": "#12332c"}
write("reglages.json", c)
time.sleep(7)
user.ShowWindow(user.GetForegroundWindow(), 6)
time.sleep(1)
shot("9-couleurs")


def corner(arrondi, accent):
    """Pixels du coin de la fenêtre de dossier laissés au fond."""
    c = read("reglages.json")
    c["verre"] |= {"arrondi": arrondi, "accent": accent, "teinte": "#ffffff", "durete": 100}
    write("reglages.json", c)
    time.sleep(6.5)
    h = find("ShadeFichiers")
    user.SetForegroundWindow(h)
    time.sleep(1)
    x, _, _, y = rect(h)
    im = ImageGrab.grab((x, y - 40, x + 40, y)).convert("L")
    shot(f"9-arrondi-{arrondi}")
    return sum(im.getpixel((i, 39 - i)) < 200 for i in range(1, 20))


cut = [corner(0, "#3fa9ff"), corner(20, "#2fd08a"), corner(48, "#ff8a1f")]
check("les fenêtres suivent l’arrondi", cut[0] <= 1 < cut[1] < cut[2], cut)
if "statusLine" in linked:
    for w in [w for w in (find("ShadeFichiers"), find("ShadeFichiers")) if w]:
        user.ShowWindow(w, 6)
    c = read("reglages.json")
    c["modules"] = [{"module": m2, "visible": m2 in ("usage", "clock", "buddy")} for m2 in ("usage", "buddy", "clock", "system", "disk", "media", "weather", "network", "ip", "mic", "volume")]
    write("reglages.json", c)
    time.sleep(8)
    shot("9-module-usage")
    press(0x5B, ord("M"))
    time.sleep(2)

    def tool(event, name=""):
        h3 = linked["hooks"][event][-1]["hooks"][0]
        d3 = {"session_id": "b", "hook_event_name": event, "tool_name": name, "cwd": "C:\\dev\\projet", "tool_input": {"command": "SECRET"}}
        t3 = time.time()
        r3 = subprocess.run([h3["command"], *h3["args"]], env=env, input=json.dumps(d3).encode(), capture_output=True)
        return r3.returncode == 0 and not r3.stdout, (time.time() - t3) * 1000

    tool("Stop")
    json.load(open(os.path.join(home, "usage-ia.json")))
    d4 = read("usage-ia.json")
    d4["sessions"].pop("a", None)
    write("usage-ia.json", d4)
    for n3, (event, name) in enumerate((("PreToolUse", "Bash"), ("PreToolUse", "Read"), ("UserPromptSubmit", ""), ("Stop", ""))):
        ok, ms = tool(event, name)
        time.sleep(2.2)
        shot(f"B-compagnon-{n3}")
        check(f"compagnon : {event} {name}", ok and "SECRET" not in open(os.path.join(home, "usage-ia.json"), encoding="utf-8").read(), f"{ms:.0f} ms")
    check("compagnon : geste retenu", tool("PreToolUse", "Read")[0] and read("usage-ia.json")["sessions"]["b"]["geste"] == "lire")
    weigh(p, "compagnon animé")
    press(0x5B, 0x10, ord("M"))
    time.sleep(1)
    press(0x5B, ord("M"))
    time.sleep(2)
    h, spot = 0, None
    user.WindowFromPoint.argtypes = [ctypes.wintypes.POINT]
    while not spot and (h := user.FindWindowExW(None, h, "ShadeModule", None)):
        a, b2, c2, d2 = rect(h)
        for px, py in ((a + 25, b2 + 25), (c2 - 25, d2 - 25), ((a + c2) // 2, (b2 + d2) // 2)):
            if user.WindowFromPoint(ctypes.wintypes.POINT(px, py)) == h:
                spot = (px, py)
    check("module atteignable", bool(spot))
    if spot:
        click(*spot, True)
        m = menus()[0]
        glide(spot, (m[0] + 60, m[1] + 319))
        time.sleep(0.5)
        shot("9-services")
        new = [v for v in menus() if v != m]
        if new:
            to = (new[0][0] + 80, new[0][1] + 86)
            glide((m[0] + 60, m[1] + 319), to)
            click(*to)
        check("services : saisie de la bourse", until(lambda: bool(find("ShadeSaisie")), 3))
        shot("9-services-saisie")
        for c2 in "AIR":
            press(ord(c2))
        press(0x0D)
        for c2 in "BTC":
            press(ord(c2))
        press(0xBD)
        for c2 in "EURX":
            press(ord(c2))
        press(0x08)
        shot("9-services-saisie")
        keep = read("reglages.json")
        press(0x11, 0x0D)
        check("services : bourse enregistrée", until(lambda: read("reglages.json").get("bourse", {}).get("valeurs") == ["AIR", "BTC-EUR"], 4), read("reglages.json").get("bourse"))
        write("reglages.json", keep)
        time.sleep(1)
    press(0x5B, 0x10, ord("M"))
    time.sleep(1)
    follow()
    check("suivi retiré sans trace", until(lambda: json.load(open(sett)) == own, 5), open(sett).read()[:300])
c = read("reglages.json")
c["verre"] |= {"arrondi": 20, "accent": "#17b8a6", "teinte": "#12332c", "durete": 62}
write("reglages.json", c)
time.sleep(6.5)
shot("9-verre")
weigh(p, "tout ouvert, au repos")

hits = []


class Site(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        hits.append(self.path)
        self.send_response(500 if "panne" in self.path else 200)
        self.end_headers()

    def log_message(self, *_):
        pass


web = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site)
threading.Thread(target=web.serve_forever, daemon=True).start()
local = f"127.0.0.1:{web.server_port}"
c = read("reglages.json")
c["modules"] = [{"module": m2, "visible": True, "variante": v2} for m2, v2 in (("disk", 1), ("sites", 0), ("system", 1), ("clock", 0))]
c["sites"] = {"minutes": 1, "cibles": [{"nom": n2, "adresse": a2} for n2, a2 in (("Site", f"http://{local}/ok"), ("En panne", f"http://{local}/panne"), ("Port ouvert", local), ("Port fermé", "127.0.0.1:9"))]}
write("reglages.json", c)
subprocess.run([exe, "--reglages"], env=env, check=True)
check("centre de commande", until(lambda: find("ShadeReglages"), 6))
time.sleep(6)
check("services web interrogés", "/ok" in hits and "/panne" in hits, hits)
g = find("ShadeReglages")
gx, gy, gr, gb = rect(g)
print("ETAT centre", (gx, gy, gr, gb), area())


def centre(n):
    click(gx + 100, gy + 66 + n * 42 + 18)
    time.sleep(0.4)


def verre(k):
    return read("reglages.json")["verre"].get(k)


centre(0)
shot("A-centre-0")
user.WindowFromPoint.argtypes = [ctypes.wintypes.POINT]
check("les nouveaux modules restent derrière", all(user.WindowFromPoint(ctypes.wintypes.POINT(gx + dx, gb - 60)) == g for dx in (300, 560, 700, 850)))
click(gx + 781, gy + 119)
check("centre : accent", until(lambda: verre("accent") == "#3fa9ff", 3), verre("accent"))
click(gx + 577, gy + 119)
check("centre : accent d’origine", until(lambda: verre("accent") == "#ff1654", 3), verre("accent"))
user.SetCursorPos(gx + 700, gy + 323)
time.sleep(0.2)
user.mouse_event(2, 0, 0, 0, 0)
glide((gx + 700, gy + 323), (gx + 809, gy + 323))
user.mouse_event(4, 0, 0, 0, 0)
check("centre : dureté au curseur", until(lambda: 88 <= verre("durete") <= 91, 3), verre("durete"))
click(gx + 809 - 65, gy + 323)
check("centre : dureté au clic", until(lambda: verre("durete") == 62, 3), verre("durete"))
click(gx + 875, gy + 265)
check("centre : verre coupé", until(lambda: verre("actif") is False, 3))
time.sleep(1)
shot("A-centre-opaque")
click(gx + 875, gy + 265)
check("centre : verre rendu", until(lambda: verre("actif") is True, 3))
c = read("reglages.json")
c["interface"] = c["police"] = "Segoe UI"
write("reglages.json", c)
time.sleep(6)
shot("A-centre-police")
c["interface"], c["police"] = "dmsans", "doto"
write("reglages.json", c)
centre(2)
seen = lambda k: next(m2["visible"] for m2 in read("reglages.json")["modules"] if m2["module"] == k)
time.sleep(5)
shot("A-centre-1")
click(gx + 875, gy + 525)
check("centre : module masqué", until(lambda: seen("system") is False, 3))
click(gx + 875, gy + 525)
check("centre : module affiché", until(lambda: seen("system") is True, 3))
centre(3)
shot("A-centre-2")
click(gx + 875, gy + 375)
check("centre : corbeille de la barre", until(lambda: read("dock.json")["corbeille"] is False, 3))
click(gx + 875, gy + 375)
check("centre : corbeille rendue", until(lambda: read("dock.json")["corbeille"] is True, 3))
centre(4)
shot("A-centre-3")
click(gx + 875, gy + 361)
check("centre : fichiers cachés", until(lambda: read("fichiers.json")["caches"] is True, 3))
click(gx + 875, gy + 361)
check("centre : fichiers cachés, retour", until(lambda: read("fichiers.json")["caches"] is False, 3))
centre(1)
shot("A-centre-fond")
for n2 in (5, 6, 7, 8):
    centre(n2)
    shot(f"A-centre-{n2}")
press(0x5B, ord("M"))
time.sleep(2)
shot("A-modules-neufs")
subprocess.run([exe, "--reglages"], env=env, check=True)
time.sleep(1)
check("centre : revient devant", user.GetForegroundWindow() == g, title(user.GetForegroundWindow()))
press(0x1B)
check("centre : Échap ferme", until(lambda: not find("ShadeReglages"), 3))
lost = 0
for turn in range(4):
    subprocess.run([exe, "--reglages"], env=env, check=True)
    until(lambda: find("ShadeReglages"), 6)
    time.sleep(1.5)
    x0, y0, x1, y1 = rect(find("ShadeReglages"))
    user.SetCursorPos(x0 + 400, y0 + 300)
    time.sleep(0.3)
    user.SetCursorPos(x1 - 30, y0 + 32)
    user.mouse_event(2, 0, 0, 0, 0)
    user.mouse_event(4, 0, 0, 0, 0)
    if not until(lambda: not find("ShadeReglages"), 3):
        lost += 1
        press(0x1B)
        until(lambda: not find("ShadeReglages"), 3)
check("centre : clic éclair sur la croix", lost == 0, lost)
veil = user.CreateWindowExW(0x80000 | 0x20 | 0x8 | 0x80, "Static", "voile", 0x90000000, 0, 0, user.GetSystemMetrics(0), user.GetSystemMetrics(1), None, None, None, None)
user.SetLayeredWindowAttributes(veil, 0, 20, 2)
press(0x12)
user.SetForegroundWindow(veil)
ahead = user.GetForegroundWindow() == veil
time.sleep(2.5)
bar_up = find("ShadeDock", "Barre SHADE")
check("la barre reste sous un voile transparent", bool(bar_up) and user.IsWindowVisible(bar_up), (ahead, bar_up))
print("ETAT voile devant", ahead, flush=True)
user.DestroyWindow(veil)


def calm(seconds):
    m = ctypes.create_string_buffer(64)
    end = time.time() + seconds
    while time.time() < end:
        while user.PeekMessageW(m, None, 0, 0, 1):
            user.DispatchMessageW(m)
        time.sleep(0.05)


def lead(h):
    press(0x12)
    user.SetForegroundWindow(h)
    calm(1.2)
    return user.GetForegroundWindow() == h


def bar_seen():
    return bool(user.IsWindowVisible(bar_up))


movie = user.CreateWindowExW(0x40000, "Static", "film", 0x90000000, 0, 0, user.GetSystemMetrics(0), user.GetSystemMetrics(1), None, None, None, None)
print("ETAT film devant", lead(movie), flush=True)
check("plein écran : barre cachée", not bar_seen())
small = user.CreateWindowExW(0x40000 | 0x8, "Static", "volume", 0x90000000, 40, 40, 240, 160, None, None, None, None)
print("ETAT volume devant", lead(small), flush=True)
check("plein écran sans le clavier : barre cachée", not bar_seen())
shot("A-plein-ecran-sans-clavier")
note = user.CreateWindowExW(0x40000, "Static", "note", 0x90000000, 300, 200, 300, 200, None, None, None, None)
print("ETAT note devant", lead(note), flush=True)
check("fenêtre ordinaire devant : barre visible", bar_seen())
for h in (note, small, movie):
    user.DestroyWindow(h)
calm(1.2)
check("plein écran fermé : barre visible", bar_seen())
time.sleep(0.5)

vues = os.path.join(out, "vues")
os.makedirs(vues)
im = Image.new("RGB", (3000, 2000), (220, 40, 40))
im.paste((40, 180, 80), (1500, 0, 3000, 1000))
im.paste((40, 80, 220), (0, 1000, 1500, 2000))
im.paste((240, 240, 240), (1500, 1000, 3000, 2000))
im.save(os.path.join(vues, "image 1.png"))
exif = Image.Exif()
exif[274] = 6
im.resize((1500, 1000)).save(os.path.join(vues, "image 2.jpg"), exif=exif, quality=95)
gif = [Image.new("RGB", (300, 200), c3) for c3 in ((250, 0, 0), (0, 0, 250))]
gif[0].save(os.path.join(vues, "image 10.gif"), save_all=True, append_images=gif[1:], duration=400, loop=0)
veil = Image.new("RGBA", (400, 400), (0, 0, 0, 0))
ImageDraw.Draw(veil).ellipse((50, 50, 350, 350), fill=(255, 200, 0, 255))
veil.save(os.path.join(vues, "image 11.png"))
with open(os.path.join(vues, "image 12.jpg"), "w") as f2:
    f2.write("ceci n’est pas une image")


def dot(fx, fy):
    a, b2, c2, d2 = rect(find("ShadeImages"))
    return ImageGrab.grab().getpixel((int(a + (c2 - a) * fx), int(b2 + 46 + (d2 - b2 - 46) * fy)))


def like(p2, q2):
    return all(abs(i2 - j2) < 30 for i2, j2 in zip(p2, q2))


red, blue, white = (220, 40, 40), (40, 80, 220), (240, 240, 240)
t0 = time.perf_counter()
subprocess.Popen([exe, os.path.join(vues, "image 1.png")], env=env)
check("visionneuse : ouverte", until(lambda: find("ShadeImages"), 6))
check("visionneuse : image dessinée", until(lambda: like(dot(0.4, 0.4), red) and like(dot(0.6, 0.6), white), 6), f"{(time.perf_counter() - t0) * 1000:.0f} ms")
v = find("ShadeImages")
user.SetCursorPos(500, 300)
time.sleep(0.5)
shot("C-visionneuse-1")
press(ord("R"))
time.sleep(0.4)
check("visionneuse : rotation", like(dot(0.45, 0.45), blue) and like(dot(0.55, 0.45), red), (dot(0.45, 0.45), dot(0.55, 0.45)))
press(0x27)
check("visionneuse : suivante, ordre naturel", until(lambda: title(v) == "image 2.jpg", 3), title(v))
time.sleep(0.8)
check("visionneuse : photo redressée", like(dot(0.45, 0.45), blue) and like(dot(0.55, 0.45), red), (dot(0.45, 0.45), dot(0.55, 0.45)))
press(ord("1"))
time.sleep(1.2)
shot("C-visionneuse-2")
press(0x27)
check("visionneuse : troisième", until(lambda: title(v) == "image 10.gif", 3), title(v))
seen3 = set()
until(lambda: seen3.add(dot(0.5, 0.5)[0] > 128) or len(seen3) == 2, 5)
check("visionneuse : GIF animé", len(seen3) == 2)
press(0x27)
time.sleep(0.8)
shot("C-visionneuse-3")
press(0x27)
time.sleep(0.8)
shot("C-visionneuse-4")
press(0x24)
check("visionneuse : retour au début", until(lambda: title(v) == "image 1.png", 3), title(v))
press(0x7A)
time.sleep(1)
shot("C-visionneuse-plein")
check("visionneuse : plein écran", rect(v) == (0, 0, user.GetSystemMetrics(0), user.GetSystemMetrics(1)), rect(v))
weigh(p, "visionneuse en plein écran", lambda: user.mouse_event(0x0800, 0, 0, 120, 0), 2)
press(0x1B)
time.sleep(0.6)
check("visionneuse : retour en fenêtre", rect(v)[0] > 0, rect(v))
press(0x2E)
check("visionneuse : corbeille", until(lambda: not os.path.exists(os.path.join(vues, "image 1.png")), 6))
check("visionneuse : passe à la suivante", until(lambda: title(v) == "image 2.jpg", 4), title(v))
press(0x5D)
time.sleep(0.4)
shot("C-visionneuse-menu")
press(0x1B)
press(0x1B)
check("visionneuse : Échap ferme", until(lambda: not find("ShadeImages"), 3))
subprocess.run([exe, vues], env=env, check=True)
time.sleep(2)
press(0x24)
press(0x0D)
check("visionneuse : depuis un dossier", until(lambda: find("ShadeImages"), 4) and until(lambda: title(find("ShadeImages")).startswith("image"), 3))
press(0x1B)
press(0x11, ord("W"))
time.sleep(0.5)

back = os.path.join(out, "retour")
os.makedirs(os.path.join(back, "dest"))
with open(os.path.join(back, "alpha.txt"), "w") as f4:
    f4.write("alpha")
here = lambda *n6: os.path.exists(os.path.join(back, *n6))
subprocess.run([exe, back], env=env, check=True)
time.sleep(1.5)
press(0x11, 0x10, ord("N"))
time.sleep(0.5)
press(0x0D)
check("annuler : dossier créé", here("Nouveau dossier"))
press(0x11, ord("Z"))
check("annuler : création", until(lambda: not here("Nouveau dossier"), 8))
time.sleep(1.2)
press(ord("A"))
press(0x2E)
check("annuler : fichier supprimé", until(lambda: not here("alpha.txt"), 8))
time.sleep(1.2)
click(700, 560, right=True)
shot("E-annuler-menu")
press(0x1B)
press(0x11, ord("Z"))
check("annuler : suppression", until(lambda: here("alpha.txt"), 8))
time.sleep(1.2)
press(ord("A"))
press(0x71)
for c in "BETA":
    press(ord(c))
press(0x0D)
check("annuler : fichier renommé", until(lambda: here("beta.txt"), 8), os.listdir(back))
time.sleep(1.2)
press(0x11, ord("Z"))
check("annuler : renommage", until(lambda: here("alpha.txt") and not here("beta.txt"), 8), os.listdir(back))
time.sleep(1.2)
press(ord("A"))
press(0x11, ord("C"))
press(0x11, ord("V"))
check("annuler : fichier copié", until(lambda: here("alpha - Copie.txt"), 8), os.listdir(back))
time.sleep(1.2)
press(0x11, ord("Z"))
check("annuler : copie", until(lambda: not here("alpha - Copie.txt"), 8) and here("alpha.txt"), os.listdir(back))
time.sleep(1.2)
press(ord("A"))
press(0x11, ord("X"))
press(0x24)
press(0x0D)
time.sleep(1)
press(0x11, ord("V"))
check("annuler : fichier déplacé", until(lambda: here("dest", "alpha.txt") and not here("alpha.txt"), 8), os.listdir(back))
time.sleep(1.2)
press(0x11, 0x10, ord("N"))
time.sleep(0.5)
press(0x0D)
time.sleep(0.8)
user.keybd_event(0x11, 0, 0, 0)
for _ in range(6):
    user.keybd_event(ord("Z"), 0, 0, 0)
    time.sleep(0.4)
user.keybd_event(ord("Z"), 0, 2, 0)
user.keybd_event(0x11, 0, 2, 0)
check("annuler : une seule fois si la touche reste enfoncée", until(lambda: not here("dest", "Nouveau dossier"), 5) and here("dest", "alpha.txt"), os.listdir(os.path.join(back, "dest")))
time.sleep(1)
press(0x11, ord("Z"))
check("annuler : déplacement", until(lambda: here("alpha.txt") and not here("dest", "alpha.txt"), 8), os.listdir(back))
time.sleep(0.4)
shot("E-annuler-fin")
press(0x11, ord("W"))
time.sleep(0.5)

clips = os.path.join(out, "captures")
c = read("reglages.json")
c["captures"] = {"dossier": clips}
write("reglages.json", c)
snip = lambda: find("ShadeCapture")
taken = lambda: sorted((os.path.join(clips, n3) for n3 in os.listdir(clips)), key=os.path.getmtime) if os.path.isdir(clips) else []


def drag(a, b):
    user.SetCursorPos(*a)
    time.sleep(0.15)
    user.mouse_event(2, 0, 0, 0, 0)
    glide(a, b)
    time.sleep(0.1)
    user.mouse_event(4, 0, 0, 0, 0)
    time.sleep(0.3)


def newest(count):
    ok = until(lambda: len(taken()) == count and os.path.getsize(taken()[-1]) > 100, 8)
    time.sleep(0.3)
    return Image.open(taken()[-1]).convert("RGB") if ok else Image.new("RGB", (1, 1))


scr = (user.GetSystemMetrics(0), user.GetSystemMetrics(1))
subprocess.Popen(["notepad.exe"])
until(lambda: "Notepad" in title(user.GetForegroundWindow()), 10)
note = user.GetForegroundWindow()
user.MoveWindow(note, 120, 120, 640, 420, True)
time.sleep(1)
before = ImageGrab.grab()
user.SetCursorPos(400, 300)
t0 = time.perf_counter()
user.keybd_event(0x2C, 0, 0, 0)
opened = until(snip, 5)
took = (time.perf_counter() - t0) * 1000
user.keybd_event(0x2C, 0, 2, 0)
check("capture : touche Impr. écran", opened, f"{took:.0f} ms")
check("capture : couvre tous les écrans", rect(snip()) == (0, 0, *scr), rect(snip()))
check("capture : au premier plan", until(lambda: user.GetForegroundWindow() == snip(), 2), title(user.GetForegroundWindow()))
time.sleep(0.4)
shot("D-capture-fenetre")
drag((130, 130), (530, 380))
look = ImageGrab.grab()
check("capture : sélection affichée", look.getpixel((700, 300)) != before.getpixel((700, 300)) and look.getpixel((300, 300)) == before.getpixel((300, 300)), (look.getpixel((700, 300)), look.getpixel((300, 300))))
shot("D-capture-zone")
bx = lambda n4: (530 - 278 + 6 + 38 * n4 + 19, 413)
red2 = ImageGrab.grab().getpixel((bx(6)[0] - 13, bx(6)[1]))
check("capture : outils affichés", red2[0] > 150 and red2[1] < 90, red2)
click(*bx(3))
drag((135, 150), (330, 172))
click(*bx(1))
drag((490, 350), (350, 260))
click(*bx(2))
drag((170, 230), (310, 330))
press(0x11, ord("Z"))
click(*bx(0))
drag((350, 200), (490, 230))
shot("D-capture-retouche")
press(0x0D)
check("capture : validée", until(lambda: not snip(), 3))
im = newest(1)
check("capture : enregistrée à la bonne taille", im.size == (400, 250), im.size)
under = im.crop((6, 21, 199, 41)).getcolors()
check("capture : zone masquée unie", under is not None and len(under) == 1 and len(before.crop((136, 151, 329, 171)).getcolors(9999)) > 9, under and len(under))
clean = before.crop((130, 130, 530, 380)).convert("RGB")
check("capture : fidèle à l’écran", im.crop((5, 100, 20, 240)).tobytes() == clean.crop((5, 100, 20, 240)).tobytes())
pasted = ImageGrab.grabclipboard()
check("capture : dans le presse-papiers", pasted is not None and not isinstance(pasted, list) and pasted.convert("RGB").tobytes() == im.tobytes(), pasted)
check("capture : note affichée", until(lambda: find("ShadeCaptureNote"), 2))
shot("D-capture-note")
n5 = rect(find("ShadeCaptureNote"))
im.save(os.path.join(out, "D-capture-resultat.png"))
click(n5[0] + 150, n5[1] + 60)
check("capture : la note ouvre la visionneuse", until(lambda: find("ShadeImages"), 5) and until(lambda: title(find("ShadeImages")).startswith("Capture"), 3))
time.sleep(0.5)
press(0x1B)
until(lambda: not find("ShadeImages"), 3)
user.SetForegroundWindow(note)
time.sleep(0.6)
press(0x2C)
until(snip, 3)
click(400, 300)
press(0x0D)
im = newest(2)
near = lambda s2: abs(s2[0] - 640) < 20 and abs(s2[1] - 420) < 12
check("capture : une fenêtre au clic", near(im.size), im.size)
user.SetForegroundWindow(note)
time.sleep(0.6)
press(0x12, 0x2C)
im = newest(3)
check("capture : Alt+Impr. écran", near(im.size) and not snip(), im.size)
press(0x5B, 0x2C)
im = newest(4)
check("capture : Windows+Impr. écran", im.size == scr, im.size)
check("capture : le menu ne s’ouvre pas", not find("ShadeDock", "Menu SHADE"))
press(0x2C)
until(snip, 3)
press(0x20)
time.sleep(0.4)
shot("D-capture-ecran")
press(0x1B)
check("capture : Échap annule", until(lambda: not snip(), 3) and until(lambda: False, 1) is False and len(taken()) == 4, len(taken()))
game = subprocess.Popen([sys.executable, "-c", "import tkinter as t; r = t.Tk(); r.title('Jeu'); r.overrideredirect(1); r.configure(bg='#204060'); r.geometry('%dx%d+0+0' % (r.winfo_screenwidth(), r.winfo_screenheight())); r.after(300, r.focus_force); r.mainloop()"])
until(lambda: find("TkTopLevel", "Jeu") or find(None, "Jeu"), 30)
time.sleep(1)
click(500, 300)
play = user.GetForegroundWindow()
dock = lambda: find("ShadeDock", "Barre SHADE")
check("capture en jeu : barre cachée avant", rect(play) == (0, 0, *scr) and until(lambda: not dock(), 3), (title(play), rect(play)))
press(0x2C)
until(snip, 3)
check("capture en jeu : barre cachée pendant", not until(dock, 1.5))
drag((200, 200), (500, 400))
press(0x0D)
until(lambda: not snip(), 3)
check("capture en jeu : le jeu reprend la main", until(lambda: user.GetForegroundWindow() == play, 1), title(user.GetForegroundWindow()))
check("capture en jeu : barre cachée après", not until(dock, 1.5))
newest(5)
game.kill()
until(dock, 3)
subprocess.run([exe, "--capture"], env=env, check=True)
check("capture : depuis la commande", until(snip, 4))
press(0x1B)
until(lambda: not snip(), 3)
subprocess.run(["taskkill", "/F", "/IM", "notepad.exe"], capture_output=True)
subprocess.run([exe, "--reglages"], env=env, check=True)
time.sleep(1.2)
g = find("ShadeReglages")
gx, gy, gr, gb = rect(g)
centre(5)
shot("A-centre-captures")
press(0x1B)
time.sleep(0.5)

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

def shell():
    h = user.GetShellWindow()
    return owner(h) if h else ""


def shades():
    return [q for q in psutil.process_iter(["name", "cmdline"]) if q.info["name"] == "shade.exe"]


def child():
    return next((q for q in shades() if "--bureau" in (q.info["cmdline"] or [])), None)


def up():
    return child() and find("ShadePlan") and find("ShadeDock", "Barre SHADE")


write("dock.json", read("dock.json") | {"remplacer_barre": False})
write("reglages.json", read("reglages.json") | {"modules_actifs": True})
subprocess.Popen([exe], env=env)
until(lambda: find("ShadeDock", "Barre SHADE"))
time.sleep(2)
at = time.perf_counter()
s = subprocess.Popen([exe, "--session"], env=env)
check("session : SHADE prend la place", until(up, 45), f"{time.perf_counter() - at:.1f} s, bureau tenu par « {shell()} »")
time.sleep(6)
left = [q.info["name"] for q in psutil.process_iter(["name"]) if q.info["name"] in ("explorer.exe", "ShellAppRuntime.exe", "StartMenuExperienceHost.exe", "SearchHost.exe", "ShellExperienceHost.exe")]
check("session : explorer.exe fermé", "explorer.exe" not in left, left)
shot("10-session")
mem = lambda n: sum(q.memory_info().private for q in psutil.process_iter(["name"]) if q.info["name"] == n) / 2**20
print(f"MESURE session : shade.exe {mem('shade.exe'):.1f} Mo, ShellAppRuntime.exe {mem('ShellAppRuntime.exe'):.1f} Mo")
check("session : place réservée", area()[3] < user.GetSystemMetrics(1), area())
for n7 in (40, 52, 64):
    user.PostMessageW(find("ShadeDock", "Barre SHADE"), 0x8004, n7, 0)
    time.sleep(0.15)
check("session : bulle du volume", until(lambda: find("ShadeDock", "Volume SHADE"), 2))
shot("10c-volume")
check("session : bulle du volume refermée", until(lambda: not find("ShadeDock", "Volume SHADE"), 4))

user.SetCursorPos(500, 260)
time.sleep(0.3)
click(500, 260, True)
press(ord("A"))
press(ord("A"))
press(0x0D)
time.sleep(1)
shot("10b-bureau-sans-icones")
check("session : icônes masquées", until(lambda: read("bureau.json").get("masquees") is True, 3))
click(500, 260, True)
press(ord("A"))
press(ord("A"))
press(0x0D)
check("session : icônes de retour", until(lambda: read("bureau.json").get("masquees") is False, 3))
time.sleep(1)


def pixel(x9, y9):
    return ImageGrab.grab().getpixel((x9, y9))


clear = pixel(700, 200)
fake = os.path.join(out, "faux")
os.makedirs(fake)
code = os.path.join(fake, "bureau.py")
with open(code, "w", encoding="utf-8") as f9:
    f9.write("""import ctypes, ctypes.wintypes as t
u, g = ctypes.windll.user32, ctypes.windll.gdi32
u.DefWindowProcW.argtypes = [t.HWND, t.UINT, t.WPARAM, t.LPARAM]
P = ctypes.WINFUNCTYPE(ctypes.c_ssize_t, t.HWND, t.UINT, t.WPARAM, t.LPARAM)
proc = P(lambda h, m, w, l: u.DefWindowProcW(h, m, w, l))
class C(ctypes.Structure):
    _fields_ = [("style", t.UINT), ("proc", P), ("a", ctypes.c_int), ("b", ctypes.c_int), ("inst", t.HINSTANCE), ("icon", t.HANDLE), ("cur", t.HANDLE), ("bg", t.HANDLE), ("menu", t.LPCWSTR), ("name", t.LPCWSTR)]
g.GetStockObject.restype = t.HANDLE
u.RegisterClassW(ctypes.byref(C(0, proc, 0, 0, None, None, None, g.GetStockObject(4), None, "Progman")))
u.CreateWindowExW.restype = t.HWND
h = u.CreateWindowExW(0x80, "Progman", "Program Manager", 0x80000000, 0, 0, 4000, 3000, None, None, None, None)
u.SetWindowPos(t.HWND(h), t.HWND(0), 0, 0, 0, 0, 0x53)
m = t.MSG()
while u.GetMessageW(ctypes.byref(m), None, 0, 0) > 0:
    u.DispatchMessageW(ctypes.byref(m))
""")
base9 = sys.base_prefix
shutil.copy(os.path.join(base9, "python.exe"), os.path.join(fake, "explorer.exe"))
for n9 in os.listdir(base9):
    if n9.lower().endswith(".dll"):
        shutil.copy(os.path.join(base9, n9), fake)
intrus = subprocess.Popen([os.path.join(fake, "explorer.exe"), code], env={**os.environ, "PYTHONHOME": base9})


def there9():
    h = None
    while h := user.FindWindowExW(None, h, "Progman", None):
        pid = ctypes.c_ulong()
        user.GetWindowThreadProcessId(ctypes.c_void_p(h), ctypes.byref(pid))
        if pid.value == intrus.pid:
            return h
    return 0


user.FindWindowExW.restype = ctypes.c_void_p
user.FindWindowExW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_wchar_p, ctypes.c_wchar_p]
check("session : un autre bureau s’ouvre", until(there9, 8))
t9, dark9 = time.time(), 0
while time.time() - t9 < 4:
    dark9 += pixel(700, 200) == (0, 0, 0)
    time.sleep(0.05)
shot("10c-intrus")
check("session : l’Explorateur revenu est caché aussitôt", dark9 <= 6 and there9() and pixel(700, 200) == clear, (dark9, pixel(700, 200)))
j9 = open(os.path.join(home, "journal-demarrage.txt"), encoding="utf-8").read()
check("session : le journal dit qui l’a lancé", "est revenu, lancé par python" in j9 and "SHADE prêt en" in j9, j9[-600:])
intrus.kill()

plain = Image.new("RGB", (800, 600), (20, 160, 90))
folder9 = os.path.join(out, "fonds")
os.makedirs(folder9)
plain.save(os.path.join(folder9, "vert.png"))
Image.new("RGB", (800, 600), (200, 60, 160)).save(os.path.join(folder9, "rose.png"))
w9 = read("fonds.json")
check("session : fonds retenus", bool(w9["ecrans"]), w9)
subprocess.run([exe, os.path.join(folder9, "vert.png")], env=env, check=True)
until(lambda: find("ShadeImages"), 4)
time.sleep(1)
press(0x5D)
time.sleep(0.4)
press(ord("D"))
press(ord("D"))
press(0x0D)
time.sleep(1)
press(0x1B)
check("session : fond d’écran changé", until(lambda: like(pixel(700, 200), (20, 160, 90)), 5), pixel(700, 200))
shot("10d-fond")
test = os.path.join(out, "session")
os.makedirs(os.path.join(test, "Cible"), exist_ok=True)
with open(os.path.join(test, "note.txt"), "w") as f:
    f.write("essai")
subprocess.run([exe, "--fichiers", test], env=env)
until(lambda: find("ShadeFichiers"))
time.sleep(1.5)
press(ord("N"))
press(0x71)
press(0x24)
for c in "A":
    press(ord(c))
press(0x0D)
check("session : renommer", until(lambda: os.path.exists(os.path.join(test, "anote.txt"))), os.listdir(test))
time.sleep(1.5)
press(ord("A"))
press(0x11, ord("C"))
time.sleep(1.2)
press(ord("C"))
press(0x0D)
time.sleep(1)
press(0x11, ord("V"))
check("session : copier", until(lambda: os.path.exists(os.path.join(test, "Cible", "anote.txt")), 20))
time.sleep(1.5)
press(ord("A"))
press(0x2E)
time.sleep(1)
shot("11-corbeille")
check("session : corbeille", until(lambda: not os.path.exists(os.path.join(test, "Cible", "anote.txt")), 20))
shot("11-session-fichiers")
f = find("ShadeFichiers")
check("session : fenêtre toujours là", until(lambda: False, 2) or bool(f and user.IsWindow(f)), journal())
press(0x5B, ord("D"))
time.sleep(3)
check("session : Win+D", bool(user.IsIconic(f)), rect(f))
shot("12-session-bureau")
press(0x5B, ord("D"))
time.sleep(1)
menu = user.FindWindowW("ShadeDock", "Menu SHADE")
seen = lambda: bool(user.IsWindowVisible(menu))
for way in ("Échap", "clic à côté", "autre fenêtre"):
    press(0x5B)
    check(f"menu SHADE : ouvert avant {way}", until(seen, 4))
    time.sleep(0.7)
    if way == "Échap":
        press(0x1B)
    elif way == "clic à côté":
        click(700, 60)
    else:
        press(0x12)
        user.SetForegroundWindow(f)
    check(f"menu SHADE : refermé par {way}", until(lambda: not seen(), 2))
    time.sleep(0.6)


def copied(t=None):
    if t is not None:
        subprocess.run(["powershell", "-NoProfile", "-Command", f"Set-Clipboard '{t}'"], check=True)
        time.sleep(0.8)
    r = subprocess.run(["powershell", "-NoProfile", "-Command", "Get-Clipboard -Raw"], capture_output=True, text=True)
    return r.stdout.strip()


press(0x5B, 0x09)
check("vue des fenêtres : ouverte par Win+Tab", until(lambda: find("ShadeVue"), 5))
time.sleep(1.2)
shot("13-vue")
press(0x1B)
check("vue des fenêtres : refermée par Échap", until(lambda: not find("ShadeVue"), 3))
time.sleep(0.5)
press(0x5B, ord("V"))
check("presse-papiers : ouvert par Win+V", until(lambda: find("ShadePresse"), 5))
time.sleep(0.8)
shot("13-presse-coupe")
check("presse-papiers : coupé au départ", read("reglages.json").get("presse_papiers") is not True)
click(rect(find("ShadePresse"))[2] - 39, rect(find("ShadePresse"))[1] + 27)
check("presse-papiers : activé", until(lambda: read("reglages.json").get("presse_papiers") is True, 4))
press(0x1B)
check("presse-papiers : refermé par Échap", until(lambda: not find("ShadePresse"), 3))
for t in ("premier texte", "un deuxième", "le troisième"):
    copied(t)
press(0x5B, ord("V"))
until(lambda: find("ShadePresse"), 5)
time.sleep(0.8)
shot("13-presse")
click(850, 500)
check("presse-papiers : refermé par un clic à côté", until(lambda: not find("ShadePresse"), 3))
time.sleep(0.5)
press(0x5B)
time.sleep(2)
for c in "NOTEPAD":
    press(ord(c))
press(0x0D)
check("session : lancer une application", until(lambda: "Notepad" in title(user.GetForegroundWindow())), title(user.GetForegroundWindow()))
time.sleep(1)
press(0x5B, ord("V"))
until(lambda: find("ShadePresse"), 5)
time.sleep(0.6)
for c in "PREMIER":
    press(ord(c))
press(0x0D)
check("presse-papiers : refermé après le choix", until(lambda: not find("ShadePresse"), 3))
time.sleep(1.2)
check("presse-papiers : texte repris", copied() == "premier texte", copied())
note = user.GetForegroundWindow()
copied("autre chose")
user.SetForegroundWindow(note)
press(0x11, ord("A"))
press(0x11, ord("C"))
time.sleep(0.6)
check("presse-papiers : collé dans l’application", copied() == "premier texte", (copied(), title(note)))
press(0x5B, 0x09)
until(lambda: find("ShadeVue"), 5)
time.sleep(1)
for c in "NOTEPAD":
    press(ord(c))
time.sleep(0.5)
shot("13-vue-recherche")
press(0x0D)
check("vue des fenêtres : fenêtre choisie", until(lambda: not find("ShadeVue") and "otepad" in title(user.GetForegroundWindow()), 4), title(user.GetForegroundWindow()))
press(0x5B, 0x25)
time.sleep(1)
n = rect(user.GetForegroundWindow())
check("session : Win+gauche", n[2] - n[0] < 560 and n[3] > 600, n)
press(0x5B, ord("I"))
check("session : Paramètres de Windows", until(lambda: find("ApplicationFrameWindow"), 25))
time.sleep(4)
shot("13-session-parametres")
q = child()
q.kill()
check("session : relancé après un plantage", until(lambda: up() and child().pid != q.pid, 40))
time.sleep(4)
user.keybd_event(0x11, 0, 0, 0)
user.keybd_event(0x12, 0, 0, 0)
user.keybd_event(0x10, 0, 0, 0)
press(ord("E"))
for k in (0x10, 0x12, 0x11):
    user.keybd_event(k, 0, 2, 0)
check("session : raccourci d’urgence", until(lambda: shell() == "explorer.exe" and bar(), 60), shell())
check("session : gardien terminé", until(lambda: s.poll() is not None, 20))
time.sleep(5)
shot("14-retour")
check("session : zone de travail rendue", until(lambda: area() == start, 20) or area()[3] < user.GetSystemMetrics(1), area())
s = subprocess.Popen([exe, "--session"], env=env)
check("session : second essai", until(up, 60))
time.sleep(3)
user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
check("session : retour par le menu", until(lambda: shell() == "explorer.exe" and bar(), 60), shell())
check("session : SHADE revient à côté", until(lambda: find("ShadeDock", "Barre SHADE") and not child(), 30))
check("aucun plantage", not journal(), journal())
if faults:
    sys.exit("échecs : " + ", ".join(faults))
