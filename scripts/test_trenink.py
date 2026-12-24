"""Zkouška tréninkové appky: ovládání z notifikace se zavřenou appkou.

Čeká nainstalovanou appku cz.venek.workout a povolené notifikace.
Spuštění: python scripts/test_trenink.py
"""
import time

import zarizeni
from zarizeni import adb, adb_events_clear, alarms, check, find, kill, state, tap

zarizeni.APP = APP = "cz.venek.workout"


def shade():
    adb("cmd", "statusbar", "expand-notifications")
    time.sleep(2)


def rang():
    events = adb("logcat", "-b", "events", "-d")
    return any("notification_alert" in line and APP in line for line in events.splitlines())


adb("input", "keyevent", "KEYCODE_WAKEUP")
adb("wm", "dismiss-keyguard")
adb("cmd", "statusbar", "collapse")
adb("am", "start", "-W", "-n", f"{APP}/cz.venek.VenekActivity")
tap("Zkouška")
check("trénink začal", state()["status"] == "set", state())
adb("input", "keyevent", "KEYCODE_HOME")
time.sleep(2)

for series in (1, 2):
    kill()
    shade()
    adb_events_clear()
    tap("Odcvičeno")
    check(f"série {series}: pauza se zavřenou appkou", state()["status"] == "rest", state())
    check("budík na konec pauzy", alarms() == 1)
    adb("cmd", "statusbar", "collapse")
    kill()
    time.sleep(12)
    now = state()
    check("pauza doběhla sama", now["status"] == "set" and now["done"] == series, now)
    check("konec pauzy upozornil", rang())

kill()
shade()
check("nadpis říká třetí sérii", find("Série 3 z 3") is not None)
tap("Odcvičeno")
check("trénink hotový", state()["status"] == "finished", state())
check("žádný budík nezůstal", alarms() == 0)
adb("cmd", "statusbar", "collapse")
print("Vše prošlo.")
