"""Zkouška na emulátoru nebo telefonu: tlačítka v notifikaci se zavřenou appkou.

Čeká běžící zařízení s nainstalovanou appkou a povolenými notifikacemi.
Spuštění: python scripts/test_pauza.py
"""
import time

from zarizeni import APP, adb, adb_events_clear, alarms, check, find, kill, state, tap, tap_running

adb("input", "keyevent", "KEYCODE_WAKEUP")
adb("wm", "dismiss-keyguard")
adb("am", "start", "-W", "-n", f"{APP}/cz.venek.VenekActivity")
tap("25 minut")
started = state()
check("timer běží", started["status"] == "running", started)
check("budík je naplánovaný", alarms() == 1, alarms())

adb("input", "keyevent", "KEYCODE_HOME")
time.sleep(2)
kill()
adb("cmd", "statusbar", "expand-notifications")
time.sleep(2)
tap_running("Pauza")
paused = state()
check("pauza se zavřenou appkou změnila stav", paused["status"] == "paused", paused)
check("budík je zrušený", alarms() == 0, alarms())
check("notifikace ukazuje Pozastaveno", find("Pozastaveno") is not None)

time.sleep(5)
kill()
tap("Pokračovat")
resumed = state()
check("pokračování se zavřenou appkou", resumed["status"] == "running", resumed)
check("konec se posunul o délku pauzy", resumed["ends_at"] - started["ends_at"] >= 5000,
      f'{resumed["ends_at"] - started["ends_at"]} ms')
check("budík je znovu naplánovaný", alarms() == 1, alarms())

kill()
tap_running("Stop")
check("stop", state()["status"] == "idle")
check("budík je zrušený", alarms() == 0, alarms())
adb("cmd", "statusbar", "collapse")

# budík se zavřenou appkou
adb("am", "start", "-W", "-n", f"{APP}/cz.venek.VenekActivity")
tap("1 minuta")
adb("input", "keyevent", "KEYCODE_HOME")
time.sleep(2)
kill()
adb_events_clear()
time.sleep(65)
check("konec zazvonil se zavřenou appkou", state()["status"] == "finished", state())
events = adb("logcat", "-b", "events", "-d")
ring = [line for line in events.splitlines() if "notification_alert" in line and APP in line]
check("konec upozornil (zvuk nebo vibrace)", bool(ring), ring[-1:] )
print("Vše prošlo.")
