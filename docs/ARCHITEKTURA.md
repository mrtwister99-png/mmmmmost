# Architektura

Ověřeno prototypem v emulátoru, kromě adaptérů a iOS.

## Hlavní myšlenka

Akce je data, ne closure. Logika je jedna čistá funkce v Rustu, kterou jde zavolat z appky i z nativního receiveru, když appka neběží.

```rust
enum Action { Start { minutes: u32 }, Pause, Resume, Stop }

fn reduce(state: State, action: Action, seen: Option<u64>, now: Millis) -> State;
```

## Cesta klepnutí na Androidu

```text
tlačítko ve widgetu nebo notifikaci
  -> Kotlin receiver (Android kvůli němu nastartuje proces, bez okna)
  -> System.loadLibrary + JNI
  -> Rust: načti stav, reduce, ulož
  -> Kotlin: překreslí podle stavu (notifikace, widget, AlarmManager)
```

## Pravidla

- **Revize:** stav má číslo revize a tlačítko venku si nese revizi, se kterou bylo nakresleno. Druhé klepnutí nebo staré tlačítko nic nezmění.
- **Atomický zápis:** nový stav se zapíše do vedlejšího souboru a přejmenuje.
- **Vše venku ze stavu:** notifikace a budík se vždy kreslí celé podle stavu, žádné jednorázové efekty.
- **Jeden zapisovatel najednou:** appka i receiver můžou běžet současně, stav je pod zámkem.
- **Čas počítá systém:** ukládá se čas konce, ne zbývající sekundy.
- **Čerstvost (zatím neuděláno):** snapshot ponese čas vzniku a expiraci.
- **Jádro neví o frameworku:** Tauri a Dioxus jsou tenké adaptéry navíc.

## Moduly

| Modul | Obsah |
| --- | --- |
| `venek-core` | stav, akce, `reduce`, úložiště; testy bez telefonu |
| `venek-android` | JNI vrstva |
| `android/` | Kotlin: receiver, notifikace, widget (`RemoteViews`), budík |
| `venek-tauri` | až po úspěšném prototypu |

## Známá omezení

- `File::lock` ze standardní knihovny Rustu na Androidu vrací „lock() not supported“; používáme `flock` z `libc`. Testy na PC tohle neodhalí.
- Dokud notifikace ukazuje tikající odpočet, `uiautomator` obrazovku nepřečte, test proto klepe podle souřadnic.
- Konec timeru se počítá podle hodin telefonu, ruční změna času ho posune.
- Po „Vynutit ukončení“ v nastavení Androidu receivery ani budíky neběží, dokud uživatel appku znovu neotevře.
- Přesné budíky mají od Androidu 12 vlastní oprávnění a pravidla v obchodě.
- Někteří výrobci agresivně zabíjejí procesy na pozadí. Musí se zkusit na skutečném telefonu.
- iOS: stejný princip by měl jít přes App Intents a staticky linkovanou Rust knihovnu. Neověřeno, potřebuje Mac.
