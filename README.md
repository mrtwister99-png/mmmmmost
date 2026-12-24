# Venek (pracovní název)

**Tvoje Rust appka, i když neběží.**

Jeden stav a jeden typ akcí v Rustu, promítnuté na widget, průběžnou notifikaci a notifikaci s tlačítky. Po klepnutí venku zpracuje akci stejný Rust kód jako uvnitř appky, i když je appka zavřená.

## Stav

Prototyp na Androidu: Rust jádro timeru, notifikace s tlačítky a widget na plochu. V emulátoru (Android 35) fungují start, pauza, pokračování, stop i konec timeru se zabitým procesem appky a widget ukazuje totéž co notifikace. Na skutečném telefonu to vyzkoušené není.

## Spuštění

```powershell
cargo test
```

```powershell
.\scripts\build.ps1
```

Se spuštěným emulátorem, nainstalovanou appkou a povolenými notifikacemi:

```powershell
python scripts/test_pauza.py
```

Pro test widgetu nejdřív přidej widget tlačítkem v appce. Souřadnice a stránku plochy v testu případně uprav:

```powershell
python scripts/test_widget.py
```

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
