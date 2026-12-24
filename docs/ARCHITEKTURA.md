# Architektura

Ověřeno prototypem v emulátoru, kromě adaptérů a iOS.

## Hlavní myšlenka

Akce je data, ne closure. Logika je jedna čistá funkce v Rustu, kterou jde zavolat z appky i z nativního receiveru, když appka neběží.

```rust
trait Surface {
    type Action: FromStr;
    fn reduce(&self, action: Self::Action, now: Millis) -> Self; // čistá funkce
    fn sync(&self, now: Millis) -> Self;                          // dožene uplynulý čas
    fn view(&self) -> View;                                       // co ukázat venku
}
```

Appka dodá jen tenhle trait. Úložiště, revize a kreslení venku dělá knihovna.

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
| `crates/venek` | `Surface`, `View`, úložiště, JNI a makro `export!` |
| `android/venek` | Kotlin knihovna: receivery, notifikace, widget, budík |
| `examples/timer`, `examples/workout` | ukázkové appky: celá logika v Rustu |
| `android/timer`, `android/workout` | jen manifest a build, žádný Kotlin |
| `crates/cargo-venek` | `cargo venek new` a `cargo venek build` |
| `venek-tauri` | zatím není |

## Známá omezení

- Přepsání tiché notifikace hlasitou nezazvoní (našel to test na telefonu). Upozornění má proto vlastní ID.
- `File::lock` ze standardní knihovny Rustu na Androidu vrací „lock() not supported“; používáme `flock` z `libc`. Testy na PC tohle neodhalí.
- Dokud notifikace ukazuje tikající odpočet, `uiautomator` obrazovku nepřečte, test proto klepe podle souřadnic.
- Konec timeru se počítá podle hodin telefonu, ruční změna času ho posune.
- Po „Vynutit ukončení“ v nastavení Androidu receivery ani budíky neběží, dokud uživatel appku znovu neotevře.
- Přesné budíky mají od Androidu 12 vlastní oprávnění a pravidla v obchodě.
- Někteří výrobci agresivně zabíjejí procesy na pozadí. Musí se zkusit na skutečném telefonu.
- iOS: stejný princip by měl jít přes App Intents a staticky linkovanou Rust knihovnu. Neověřeno, potřebuje Mac.
