"""Pomůcky pro testy na emulátoru nebo telefonu."""
import json
import re
import subprocess
import sys
import time

APP = "cz.venek.timer"

# Dokud notifikace ukazuje tikající odpočet, uiautomator obrazovku nepřečte.
# Tlačítka běžící notifikace jsou proto daná souřadnicemi (obrazovka 1080x2400,
# Android 35, naše notifikace první v seznamu). Jiné zařízení: upravit.
RUNNING_BUTTONS = {"Pauza": (236, 968), "Stop": (415, 968)}


def adb(*args):
    return subprocess.run(
        ["adb", "shell", *args], capture_output=True, text=True, encoding="utf-8"
    ).stdout.strip()


# Nadpisy notifikací, které se dají rozbalit tahem dolů.
COLLAPSIBLE = [
    "Soustředění běží",
    "Pozastaveno",
    "Série 1 z 3",
    "Série 2 z 3",
    "Série 3 z 3",
]


def find(label):
    """Střed prvku s daným textem na obrazovce, nebo None."""
    # Tikající odpočet občas výpis shodí ("could not get idle state").
    # Starý soubor se proto maže, jinak by se klepalo podle minulé obrazovky.
    adb("rm", "-f", "/sdcard/ui.xml")
    adb("uiautomator", "dump", "/sdcard/ui.xml")
    for node in re.findall(r"<node [^>]*>", adb("cat", "/sdcard/ui.xml")):
        text = re.search(r' text="([^"]*)"', node).group(1)
        if text.casefold() == label.casefold():
            x1, y1, x2, y2 = map(int, re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', node).groups())
            return (x1 + x2) // 2, (y1 + y2) // 2
    return None


def tap(label):
    for _ in range(15):
        point = find(label)
        if point:
            adb("input", "tap", str(point[0]), str(point[1]))
            time.sleep(2)
            return
        # sbalená notifikace tlačítka neukazuje
        title = next(filter(None, map(find, COLLAPSIBLE)), None)
        if title:
            x, y = map(str, title)
            adb("input", "swipe", x, y, x, str(int(y) + 400), "300")
        time.sleep(1)
    sys.exit(f"CHYBA: na obrazovce není '{label}'")


def tap_running(label):
    x, y = RUNNING_BUTTONS[label]
    adb("input", "tap", str(x), str(y))
    time.sleep(2)


def state():
    return json.loads(adb("run-as", APP, "cat", "files/state.json"))


def alarms():
    """Kolik budíků má appka právě naplánovaných."""
    dump = adb("dumpsys", "alarm")
    return len(re.findall(rf"(?:RTC|ELAPSED)(?:_WAKEUP)? #\d+: Alarm\{{[^}}]* {re.escape(APP)}\}}", dump))


def kill():
    adb("am", "kill", APP)
    time.sleep(1)
    check("proces appky neběží", adb("pidof", APP) == "")


def check(name, ok, detail=""):
    print(("OK   " if ok else "CHYBA"), name, detail)
    if not ok:
        sys.exit(1)


def adb_events_clear():
    """Vyprázdní systémový log událostí, ať se v něm hledá jen to nové."""
    adb("logcat", "-b", "events", "-c")
