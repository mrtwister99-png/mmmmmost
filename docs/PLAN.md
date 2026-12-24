# Plán

Demo: focus timer. Jen Android.

## Co je na počítači

| Máme | Poznámka |
| --- | --- |
| Rust 1.97.1, Android targety, cargo-ndk 4.1.2 | stačí na nativní knihovnu |
| Android SDK (platformy 34 až 37.1), NDK 27 a 30 | |
| JDK 21, Android Studio, adb | |
| Emulátor `tydenik_test` | image jen android-35 |
| tauri-cli 2.12.6, Node 22, pnpm | pro pozdější adaptér |

Chybí:

- image pro Android 16 (API 36), bez něj nejde vyzkoušet Live Update; průběžná notifikace na 35 jde
- Gradle v PATH (stačí wrapper v projektu, stáhne se při prvním buildu)
- Mac pro iOS

## Kroky

1. ✅ **Jádro v Rustu.** `venek-core` se stavovým automatem a testy. Hotovo: testy projdou, dvakrát poslaná akce nic nezmění.
2. ✅ **Klepnutí se zavřenou appkou** (24. 12. 2026, emulátor Android 35). Kotlin appka, notifikace s tlačítkem Pauza, receiver volá Rust. Hotovo: po `adb shell am kill` pauza změní stav a přeplánuje konec.
3. ✅ **Widget** (24. 12. 2026, emulátor). Klasický widget přes `RemoteViews` místo Glance: bez dalších knihoven a odpočet kreslí systém. Hotovo: widget a notifikace ukazují vždy totéž.
4. ✅ **Skutečný telefon** (24. 12. 2026). Tlačítka, widget, restart a funkce po švihnutí prošly. Konec timeru napoprvé přišel potichu; po opravě na telefonu pípl. Hodina nečinnosti nezkoušena.
5. ✅ **Rozhodnutí:** pokračujeme jako knihovna.
6. ✅ **Oddělit knihovnu od timeru.** `crates/venek` a `android/venek`, ověřeno v emulátoru.
7. ✅ **Druhá ukázková appka** (trénink, ověřeno v emulátoru). Ukázala, že chyběl ukazatel průběhu, hotová obrazovka a volitelné jméno Rust knihovny. Všechno doplněno.
8. ✅ **Založení nové appky jedním příkazem** (`cargo venek new`, `cargo venek build`), ověřeno v emulátoru na Windows.
9. Adaptér pro Tauri, `doctor`, iOS.

## Rozhodnutí po kroku 4

| Výsledek | Co dál |
| --- | --- |
| Funguje spolehlivě | Udělat z toho knihovnu; zvážit `liveactivity-rs` pro průběh |
| Funguje, ale stačilo by to jako doplněk | Poslat jako příspěvek do `tauri-plugin-widgets` |
| Systém to na reálných telefonech zabíjí | Skončit, stálo to jen prototyp |

## Otevřené otázky

- Komu to pomůže první: vlastní appce, nebo cizím vývojářům?
- Je po ruce fyzický Android telefon?
