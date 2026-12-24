# Venek (pracovní název)

**Tvoje Rust appka, i když neběží.**

Jeden stav a jeden typ akcí v Rustu, promítnuté na widget, průběžnou notifikaci a notifikaci s tlačítky. Po klepnutí venku zpracuje akci stejný Rust kód jako uvnitř appky, i když je appka zavřená.

## Stav

Prototyp: knihovna pro Android a dvě ukázkové appky. V emulátoru (Android 35) obě fungují i se zabitým procesem. Timer je vyzkoušený i na skutečném telefonu (tlačítka, widget, restart, upozornění na konci), trénink zatím jen v emulátoru.

## Založ si vlastní appku

Potřebuješ:

- [Rust](https://rustup.rs) a cíle pro Android: `rustup target add aarch64-linux-android x86_64-linux-android`
- [cargo-ndk](https://github.com/bbqsrc/cargo-ndk): `cargo install cargo-ndk`
- Android SDK a NDK (nejsnáz přes Android Studio), proměnnou `ANDROID_HOME`
- JDK 21

Vyzkoušeno na Windows. Na Linuxu a macOS by to mělo fungovat stejně, zatím to nikdo neověřil.

Naklonuj repozitář a v něm:

```powershell
cargo venek new cajovar --label "Čajovar"
```

```powershell
cargo venek build cajovar
```

```powershell
adb install -r android/cajovar/build/outputs/apk/debug/cajovar-debug.apk
```

První sestavení stáhne Gradle a androidí knihovny, trvá proto déle.

Appka hned funguje: obrazovka, notifikace, widget i budík. Upravuješ jen `examples/cajovar/src/lib.rs`, Kotlin psát nemusíš:

- **stav** appky (enum nebo struct), ukládá se sám
- **akce**, které jde poslat tlačítkem nebo budíkem
- `reduce`: nový stav po akci
- `view`: nadpis, text nebo odpočet, průběh, tlačítka, budík

Ukázky: [timer](examples/timer/src/lib.rs) a [trénink](examples/workout/src/lib.rs).

Zatím platí: vzhled je pevný, widget ukáže dvě tlačítka a notifikace tři, jen Android, a appka musí zůstat uvnitř tohoto repozitáře.

## Testy

```powershell
cargo test
```

Testy na emulátoru čekají nainstalovanou appku a povolené notifikace:

```powershell
python scripts/test_pauza.py
```

```powershell
python scripts/test_trenink.py
```

Pro `scripts/test_widget.py` nejdřív přidej widget timeru tlačítkem v appce. Souřadnice v testech odpovídají emulátoru 1080x2400.

## Dokumenty

- [Trh a konkurence](docs/TRH.md): co už existuje a kde zůstává díra
- [Architektura](docs/ARCHITEKTURA.md): jak to má fungovat
- [Plán](docs/PLAN.md): kroky a podmínky, kdy pokračovat a kdy skončit

## Co to není (zatím)

- reklamy, nákupy, přihlášení
- iOS (na Windows ho nejde sestavit, potřebuje Mac)
- vlastní UI framework

## Licence

Volitelně [MIT](LICENSE-MIT) nebo [Apache 2.0](LICENSE-APACHE).

Pokud výslovně neuvedeš jinak, každý příspěvek, který pošleš k zařazení do projektu, je pod oběma licencemi bez dalších podmínek.
