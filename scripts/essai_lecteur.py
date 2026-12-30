import ctypes
import json
import os
import subprocess
import sys
import time

import imageio_ffmpeg
import psutil
from PIL import ImageChops, ImageGrab, ImageStat

exe, out, vlc = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), sys.argv[3] == "vlc"
user = ctypes.windll.user32
user.SetProcessDPIAware()
os.makedirs(out, exist_ok=True)
conf = os.path.join(out, "reglages.json")
env = os.environ | {"SHADE_REGLAGES": conf}
mark = "vlc" if vlc else "windows"
faults = []
VIDEO = ["-f", "lavfi", "-i", "testsrc2=size=1280x720:rate=30:duration=20", "-f", "lavfi", "-i", "sine=frequency=440:duration=20"]


def check(name, ok, more=""):
    print("OK     " if ok else "ÉCHEC  ", f"lecteur ({mark}) :", name, more if not ok else "", flush=True)
    if not ok:
        faults.append(name)


def until(f, s=10):
    end = time.time() + s
    while time.time() < end:
        if v := f():
            return v
        time.sleep(0.15)
    return f()


def win():
    return user.FindWindowW("ShadeLecteur", None)


def rect(h=None):
    v = (ctypes.c_long * 4)()
    user.GetWindowRect(h or win(), v)
    return tuple(v)


def film():
    return user.FindWindowExW(win(), None, "ShadeEcran", None)


def grab(h=None):
    return ImageGrab.grab(rect(h), all_screens=True).convert("RGB")


def shot(n):
    ImageGrab.grab(all_screens=True).save(os.path.join(out, f"{mark}-{n}.png"))


def colours():
    h = film()
    if not (h and user.IsWindowVisible(h)):
        return False
    im = grab(h)
    r, g, b = im.getpixel((im.width * 5 // 100, im.height * 7 // 10))
    return r > 200 and g < 70 and b < 70


def moves(wait=0.8):
    a = grab(film())
    time.sleep(wait)
    return sum(ImageStat.Stat(ImageChops.difference(a, grab(film()))).mean) > 0.6


def press(c):
    user.keybd_event(c, 0, 1 if c in (0x25, 0x26, 0x27, 0x28, 0x24) else 0, 0)
    time.sleep(0.04)
    user.keybd_event(c, 0, 3 if c in (0x25, 0x26, 0x27, 0x28, 0x24) else 2, 0)
    time.sleep(0.4)


def click(x, y, right=False, times=1):
    user.SetCursorPos(x - 6, y)
    time.sleep(0.15)
    user.SetCursorPos(x, y)
    time.sleep(0.2)
    a, b = (8, 16) if right else (2, 4)
    for _ in range(times):
        user.mouse_event(a, 0, 0, 0, 0)
        time.sleep(0.06)
        user.mouse_event(b, 0, 0, 0, 0)
        time.sleep(0.06)
    time.sleep(0.5)


def facts():
    press(0x49)
    t = subprocess.run(["powershell", "-NoProfile", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-Clipboard"], capture_output=True).stdout.decode("utf-8", "replace")
    return dict(l.split(" : ", 1) for l in t.splitlines() if " : " in l)


def pace(name, low=24):
    user.SetForegroundWindow(win())
    a = facts()
    time.sleep(3)
    b = facts()
    n = lambda d, k: float(d.get(k, "0").split(" ")[0].replace(",", "."))
    v = (n(b, "Images affichées") - n(a, "Images affichées")) / max(0.1, n(b, "Depuis l’ouverture") - n(a, "Depuis l’ouverture"))
    print(f"MESURE {name} : {v:.1f} images par seconde", b, flush=True)
    check(f"{name} : cadence", v > low, v)


def players():
    v = []
    for q in psutil.process_iter(["name", "cmdline"]):
        if q.info["name"] == "shade.exe" and "--lecteur" in (q.info["cmdline"] or []):
            v.append(q)
    return v


def loaded(n):
    return any(n in m.path.lower() for q in players() for m in q.memory_maps())


def title():
    b = ctypes.create_unicode_buffer(300)
    user.GetWindowTextW(win(), b, 300)
    return b.value


def play(n):
    subprocess.Popen([exe, "--lecteur", os.path.join(base, n)], env=env)
    until(lambda: win() and title() == n)


user.PostMessageW(user.FindWindowW("ShadeHote", None), 0x10, 0, 0)
time.sleep(1)
base = os.path.join(out, "médias")
os.makedirs(base, exist_ok=True)
ff = imageio_ffmpeg.get_ffmpeg_exe()


def make(n, *a):
    p = os.path.join(base, n)
    if not os.path.exists(p):
        subprocess.run([ff, "-v", "error", "-y", *a, p], check=True)


def words(t):
    p = os.path.join(out, "mots.srt")
    with open(p, "w", encoding="utf-8") as f:
        f.write(f"1\n00:00:00,000 --> 00:00:19,000\n{t}\n")
    return p


x264 = ["-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p"]
make("Été #1 100%.mp4", *VIDEO, "-map", "0:v", "-map", "1:a", "-map", "1:a", *x264, "-c:a", "aac", "-metadata:s:a:0", "language=fre", "-metadata:s:a:1", "language=eng")
make("b.mkv", *VIDEO, "-i", words("Sous-titre d’essai"), "-map", "0", "-map", "1", "-map", "2", *x264, "-c:a", "aac", "-c:s", "srt")
make("rapide.mp4", "-f", "lavfi", "-i", "testsrc2=size=1920x1080:rate=60:duration=20", *x264)
make("c.flv", *VIDEO, "-c:v", "flv1", "-b:v", "3M", "-c:a", "libmp3lame", "-ar", "44100")
make(f"large {mark}.mkv", *VIDEO, "-vf", "scale=720:576,setsar=64/45", *(["-t", "8", "-c:v", "ffv1", "-c:a", "ac3"] if vlc else [*x264, "-c:a", "aac"]))
make("chanson 1.mp3", "-f", "lavfi", "-i", "sine=frequency=440:duration=3")
make("chanson 2.flac", "-f", "lavfi", "-i", "sine=frequency=520:duration=30")
with open(os.path.join(base, "zut.mp4"), "wb") as f:
    f.write(b"rien du tout" * 500)
with open(conf, "w", encoding="utf-8") as f:
    json.dump({"modules_actifs": False}, f)

play("Été #1 100%.mp4")
check("MP4 : image affichée", until(colours, 15))
shot("mp4")
check("MP4 : l’image avance", moves())
pace("MP4 à 30 images/s")
check("MP4 : moteur de Windows", not loaded("libvlc.dll"))
q = players()[0]
q.cpu_percent()
time.sleep(4)
print(f"MESURE lecteur ({mark}) MP4 720p : {q.memory_info().private / 2**20:.1f} Mo privés, {q.cpu_percent() / psutil.cpu_count():.2f} % du processeur")
press(0x20)
check("Espace : pause", not moves())
x0, y0, x1, y1 = rect()
before = grab(film())
click(x0 + (x1 - x0) * 3 // 4, y1 - 68)
time.sleep(1)
check("clic sur la barre : autre moment", sum(ImageStat.Stat(ImageChops.difference(before, grab(film()))).mean) > 1)
shot("avance")
press(0x25)
press(0x20)
check("Espace : reprise", moves())
click((x0 + x1) // 2, (y0 + y1) // 2, times=2)
full = lambda: rect()[2] - rect()[0] >= user.GetSystemMetrics(0) and rect()[3] - rect()[1] >= user.GetSystemMetrics(1)
check("double-clic : plein écran", until(full, 4))
time.sleep(0.5)
check("plein écran : bande noire opaque", max(grab().getpixel((300, 20))) < 6, grab().getpixel((300, 20)))
time.sleep(0.5)
user.SetCursorPos(200, 200)
pilot = user.FindWindowW("ShadePilote", None)
check("plein écran : commandes au mouvement", until(lambda: user.IsWindowVisible(pilot), 3))
shot("plein-ecran")
check("plein écran : commandes cachées ensuite", until(lambda: not user.IsWindowVisible(pilot), 6))
shot("plein-ecran-seul")
press(0x1B)
check("Échap : retour à la fenêtre", until(lambda: not full(), 4))
time.sleep(0.6)
click((x0 + x1) // 2, (y0 + y1) // 2, right=True)
time.sleep(0.6)
shot("menu")
press(0x1B)
check("menu fermé, lecteur ouvert", bool(win()))
play("rapide.mp4")
until(colours, 15)
pace("1080p à 60 images/s", 40)
play("b.mkv")
check("MKV : même fenêtre", len(players()) == 1, len(players()))
check("MKV : image affichée", until(colours, 15))
check("MKV : l’image avance", moves())
shot("mkv")
play("c.flv")
if vlc:
    check("FLV : le moteur de VLC prend le relais", until(lambda: loaded("libvlc.dll"), 40))
    check("FLV : image affichée", until(colours, 30))
    check("FLV : l’image avance", moves())
    pace("FLV par VLC")
    shot("flv")
    q = players()[0]
    q.cpu_percent()
    time.sleep(4)
    print(f"MESURE lecteur (moteur VLC) FLV 720p : {q.memory_info().private / 2**20:.1f} Mo privés, {q.cpu_percent() / psutil.cpu_count():.2f} % du processeur")
    press(0x20)
    check("VLC : pause", not moves())
    press(0x20)
    x0, y0, x1, y1 = rect()
    click((x0 + x1) // 2, (y0 + y1) // 2, times=2)
    check("VLC : plein écran au double-clic", until(full, 4))
    time.sleep(1)
    check("VLC : bande noire opaque", max(grab().getpixel((300, 20))) < 6, grab().getpixel((300, 20)))
    shot("flv-plein")
    press(0x1B)
    until(lambda: not full(), 4)
    click((x0 + x1) // 2, (y0 + y1) // 2, right=True)
    time.sleep(0.5)
    shot("flv-menu")
    press(0x1B)
else:
    time.sleep(4)
    shot("flv")
    check("FLV sans VLC : pas de plantage", bool(win()))
play(f"large {mark}.mkv")
until(colours, 15)
time.sleep(1)
a = rect(film())
check("image anamorphosée : 16/9", abs((a[2] - a[0]) / max(1, a[3] - a[1]) - 16 / 9) < 0.02, a)
shot("large")
play("zut.mp4")
time.sleep(4)
shot("casse")
check("fichier abîmé : lecteur toujours là", bool(win()) and not colours())
play("chanson 1.mp3")
time.sleep(1)
shot("musique")
check("musique : morceau suivant à la fin", not ctypes.windll.winmm.waveOutGetNumDevs() or until(lambda: title() == "chanson 2.flac", 15), title())
time.sleep(1)
shot("musique-2")
press(0x1B)
check("fermeture", until(lambda: not players(), 8))
f = os.path.join(out, "plantage.txt")
check("aucun plantage", not os.path.exists(f), os.path.exists(f) and open(f, encoding="utf-8").read())
if faults:
    sys.exit("échecs : " + ", ".join(faults))
