"""Zkouška widgetu: tlačítka se zavřenou appkou a shoda s notifikací.

Čeká nainstalovanou appku, povolené notifikace a widget přidaný na plochu
tlačítkem v appce (vlevo nahoře na stránce číslo WIDGET_PAGE).
Spuštění: python scripts/test_widget.py
"""
import time

from zarizeni import APP, adb, alarms, check, find, kill, state, tap, tap_running

# Stejný důvod jako u notifikace: tikající odpočet nejde přečíst,
# tlačítka běžícího widgetu jsou daná souřadnicemi (1080x2400, Android 35).
# O kolik stránek vpravo od první stránky plochy widget leží (emulátor: 1).
WIDGET_PAGE = 1
START = (333, 615)
PAUSE = (207, 615)


def press(point):
    adb("input", "tap", str(point[0]), str(point[1]))
    time.sleep(3)


def home():
    adb("cmd", "statusbar", "collapse")
    # dvakrát: z appky na plochu a z jiné stránky na první
    for _ in range(2):
        adb("input", "keyevent", "KEYCODE_HOME")
        time.sleep(1)
    for _ in range(WIDGET_PAGE):
        adb("input", "swipe", "900", "1400", "150", "1400", "200")
        time.sleep(2)


def shade():
    adb("cmd", "statusbar", "expand-notifications")
    time.sleep(2)


def seen(label):
    return any(find(label) for _ in range(3))


def open_app():
    adb("am", "start", "-W", "-n", f"{APP}/.MainActivity")


def both_show_paused():
    remaining = (state()["remaining"] + 999) // 1000
    clock = f"{remaining // 60}:{remaining % 60:02d}"
    home()
    check("widget ukazuje pauzu a zbývající čas", seen("Pozastaveno") and seen(clock), clock)
    shade()
    check("notifikace ukazuje totéž", seen("Pozastaveno") and seen(f"Zbývá {clock}"), clock)
    home()


adb("input", "keyevent", "KEYCODE_WAKEUP")
adb("wm", "dismiss-keyguard")
home()
open_app()
tap("Stop")
home()

kill()
press(START)
check("start z widgetu se zavřenou appkou", state()["status"] == "running", state())
check("budík je naplánovaný", alarms() == 1)

kill()
press(PAUSE)
check("pauza z widgetu", state()["status"] == "paused", state())
check("budík je zrušený", alarms() == 0)
both_show_paused()

kill()
tap("Pokračovat")
check("pokračování z widgetu", state()["status"] == "running", state())

kill()
shade()
tap_running("Pauza")
check("pauza z notifikace", state()["status"] == "paused", state())
both_show_paused()

kill()
tap("Stop")
check("stop z widgetu", state()["status"] == "idle", state())
check("widget je zase připravený", seen("Připraven"))

open_app()
tap("1 minuta")
home()
kill()
time.sleep(65)
check("po zazvonění ukazuje widget Hotovo", seen("Hotovo"))
tap("Zavřít")
check("zavření z widgetu", state()["status"] == "idle", state())
print("Vše prošlo.")
