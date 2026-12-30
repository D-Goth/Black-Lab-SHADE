import ctypes
import os
import shutil
import subprocess
import sys
import time
import winreg

import psutil
from PIL import ImageGrab

src, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
user = ctypes.windll.user32
user.SetProcessDPIAware()
user.FindWindowW.restype = user.GetShellWindow.restype = ctypes.c_void_p
os.makedirs(out, exist_ok=True)
exe = os.path.join(out, "shade.exe")
keeper = os.path.join(out, "garde.exe")
ledger = os.path.join(out, "demarrage.txt")
trace = os.path.join(out, "trace.txt")
env = os.environ | {"SHADE_REGLAGES": os.path.join(out, "reglages.json")}
LOGON = r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon"
RUN = r"Software\Microsoft\Windows\CurrentVersion\Run"
OK = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved"
INFO = r"Software\Microsoft\Windows\CurrentVersion\Explorer\SessionInfo"
HOME = os.path.join(os.environ["APPDATA"], r"Microsoft\Windows\Start Menu\Programs\Startup")
faults = []


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", "départ :", name, more, flush=True)
    if not ok:
        faults.append(name)


def until(f, s=30):
    end = time.time() + s
    while time.time() < end and not f():
        time.sleep(0.1)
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
    time.sleep(0.35)


def click(x, y):
    user.SetCursorPos(x, y)
    time.sleep(0.2)
    for f in (2, 4):
        user.mouse_event(f, 0, 0, 0, 0)
        time.sleep(0.12)
    time.sleep(0.5)


def shot(n):
    ImageGrab.grab().save(os.path.join(out, n + ".png"))


def value():
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, LOGON) as h:
            return winreg.QueryValueEx(h, "Shell")[0]
    except OSError:
        return None


def put(key, name, v, kind=winreg.REG_SZ):
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, key) as h:
        winreg.SetValueEx(h, name, 0, kind, v)


def named(n):
    return [p for p in psutil.process_iter(["name", "cmdline"]) if (p.info["name"] or "").lower() == n]


def desk():
    return [p for p in named("shade.exe") if "--bureau" in (p.info["cmdline"] or [])]


def up():
    return desk() and find("ShadePlan") and find("ShadeDock", "Barre SHADE")


def windows():
    h = user.GetShellWindow()
    pid = ctypes.c_ulong()
    user.GetWindowThreadProcessId(ctypes.c_void_p(h), ctypes.byref(pid))
    return h and pid.value in [p.pid for p in named("explorer.exe")] and find("Shell_TrayWnd")


def ran():
    return open(trace).read().split() if os.path.exists(trace) else []


def close(cls):
    h = user.FindWindowW(cls, None)
    if h:
        user.PostMessageW(ctypes.c_void_p(h), 0x10, 0, 0)


def logon(once=None):
    close("ShadeHote")
    until(lambda: not named("shade.exe") and not named("garde.exe"), 30)
    for _ in range(3):
        h = user.FindWindowW("Shell_TrayWnd", None)
        if h:
            user.PostMessageW(ctypes.c_void_p(h), 0x400 + 436, 0, 0)
        if until(lambda: not named("explorer.exe"), 10):
            break
    if named("explorer.exe"):
        subprocess.run(["taskkill", "/F", "/IM", "explorer.exe"], capture_output=True)
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, INFO) as h:
        ids = [winreg.EnumKey(h, i) for i in range(winreg.QueryInfoKey(h)[0])]
    for i in ids:
        for n in ("UserInitHasBeenRun", "RunStuffHasBeenRun", "StartupHasBeenRun"):
            try:
                winreg.DeleteKey(winreg.HKEY_CURRENT_USER, f"{INFO}\\{i}\\{n}")
            except OSError:
                pass
    if os.path.exists(trace):
        os.remove(trace)
    time.sleep(1)
    if once:
        put(RUN + "Once", "unefois", once)
    subprocess.Popen([r"C:\Windows\System32\userinit.exe"], env=env)
    return time.perf_counter()


def clean():
    for n in ("WWAHost.exe", "UserOOBEBroker.exe"):
        subprocess.run(["taskkill", "/F", "/IM", n], capture_output=True)
    time.sleep(2)


def enable():
    clean()
    subprocess.Popen([exe, "--reglages"], env=env)
    until(lambda: find("ShadeReglages"), 15)
    time.sleep(1.5)
    x, y, _, _ = rect(find("ShadeReglages"))
    click(x + 100, y + 66 + 7 * 42 + 18)
    click(x + 875, y + 183)
    until(lambda: find("ShadeSaisie"), 5)
    time.sleep(0.6)
    shot("G-option")
    press(0x25)
    press(0x0D)
    r = until(lambda: value() and "garde.exe" in value(), 6)
    if not r:
        shot(f"G-refus-{len(faults)}")
    time.sleep(0.5)
    shot("G-active")
    close("ShadeReglages")
    return r


def alert():
    r = until(lambda: find("#32770", "SHADE"), 40)
    time.sleep(0.5)
    close("#32770")
    return r


close("ShadeHote")
check("rien d’ouvert avant de commencer", until(lambda: not named("shade.exe") and not named("garde.exe"), 40), [p.info for p in named("shade.exe")])
until(windows, 30)
shutil.copy(src, exe)
say = lambda n: f'cmd /c echo {n}>>"{trace}"'
for n in ("un", "coupe"):
    put(RUN, n, say(n))
put(RUN, "etendu", f'%ComSpec% /c echo etendu>>"{trace}"', winreg.REG_EXPAND_SZ)
put(OK + r"\Run", "coupe", bytes([3] + [0] * 11), winreg.REG_BINARY)
for n in ("dossier.cmd", "refuse.cmd"):
    with open(os.path.join(HOME, n), "w") as f:
        f.write(f'@echo {n}>>"{trace}"\r\n')
put(OK + r"\StartupFolder", "refuse.cmd", bytes([3] + [0] * 11), winreg.REG_BINARY)

check("option activée", enable(), value())
check("gardien installé", os.path.exists(keeper))

t0 = logon(say("unefois"))
check("SHADE ouvre la session", until(up, 60), f"{time.perf_counter() - t0:.1f} s")
diary = lambda: open(os.path.join(out, "journal-demarrage.txt"), encoding="utf-8").read()
check("journal : option et ouverture notées", "option activée" in diary() and "ouverture de session" in diary() and "SHADE prêt en" in diary(), diary())
until(lambda: len(ran()) >= 4, 40)
time.sleep(8)
shot("G-session")
check("l’Explorateur n’est pas là", not named("explorer.exe"))
check("programmes de démarrage, une fois chacun", sorted(ran()) == ["dossier.cmd", "etendu", "un", "unefois"], ran())
check("essai compté puis effacé", os.path.exists(ledger) and until(lambda: not os.path.exists(ledger), 60))

close("ShadeHote")
check("retour à Windows par le menu", until(windows, 60))
time.sleep(12)
check("rien n’est relancé deux fois", sorted(ran()) == ["dossier.cmd", "etendu", "un", "unefois"], ran())
check("option gardée pour la prochaine fois", value() and "garde.exe" in value())

user.keybd_event(0x10, 0, 0, 0)
logon()
time.sleep(4)
user.keybd_event(0x10, 0, 2, 0)
check("Maj : Windows pour cette fois", until(windows, 60) and not desk() and value(), value())

logon()
check("à nouveau en place", until(up, 60))
for _ in range(3):
    d = desk()
    if d:
        d[0].kill()
    until(lambda: desk() and desk()[0].pid != d[0].pid or windows(), 25)
    time.sleep(1)
check("plantages répétés : Windows revient", until(windows, 60))
check("plantages répétés : expliqué", alert())
check("plantages répétés : option coupée", value() is None, value())

check("option réactivée", enable(), value())
with open(ledger, "w") as f:
    f.write("2")
logon()
check("démarrages ratés : Windows revient", until(windows, 60) and not desk())
check("démarrages ratés : expliqué", alert())
check("démarrages ratés : option coupée", value() is None, value())

check("option réactivée", enable(), value())
close("ShadeHote")
until(lambda: not named("shade.exe"), 20)
os.rename(exe, exe + ".parti")
logon()
check("programme supprimé : Windows revient", until(windows, 60))
check("programme supprimé : expliqué", alert())
check("programme supprimé : option coupée", value() is None, value())
os.rename(exe + ".parti", exe)

check("option réactivée", enable(), value())
logon()
check("à nouveau en place", until(up, 60))
subprocess.run([exe, "--rendre"], env=env, timeout=60)
check("--rendre : Windows revient", until(windows, 60))
check("--rendre : option coupée", value() is None, value())
print(diary(), flush=True)
check("journal : chaque retour expliqué", all(n in diary() for n in ("Maj maintenue", "SHADE arrêté", "abandon", "option coupée", "démarrage réussi")))
f = os.path.join(out, "plantage.txt")
check("aucun plantage", not os.path.exists(f), os.path.exists(f) and open(f, encoding="utf-8").read())
if faults:
    sys.exit("échecs : " + ", ".join(faults))
