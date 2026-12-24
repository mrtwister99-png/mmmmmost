# Trh a konkurence

Stav k 24. 12. 2026. Čísla z GitHubu a crates.io, funkce z README a zdrojáků. Nic z toho jsme zatím nespustili.

## Co už existuje

| Projekt | Co umí | Zralost |
| --- | --- | --- |
| [tauri-plugin-widgets](https://github.com/s00d/tauri-plugin-widgets) | Widgety z jednoho JSON popisu (Android, iOS, macOS, Windows, Linux), náhled v prohlížeči, `doctor`, fronta akcí, dlaždice | v0.9.0, 1 autor, 32 hvězd, 771 stažení |
| [liveactivity-rs](https://github.com/1eedaegon/liveactivity-rs) | Live Activity a Live Update pod jedním rozhraním, tlačítka, push ze serveru, nezávislé na frameworku | v1.3.1, 1 hvězda, vzniklo 11/2026, 1 424 stažení |
| [tauri-plugin-live-activity](https://github.com/1eedaegon/tauri-plugin-live-activity) | Totéž jako plugin pro Tauri | v1.4.2, 341 stažení |
| [tauri-plugin-notifications](https://github.com/Choochmeque/tauri-plugin-notifications) | Lokální i push notifikace (FCM, APNs) | 89 hvězd, 0.5 je release candidate |
| [nsh-widgets](https://github.com/SuperNSH/widgets) | Nativní widgety z jednoho stromu | v0.7.0, 24 stažení |

## Co z toho plyne

Tyhle části původního nápadu už někdo dělá:

- snapshot widgety z deklarativního popisu
- `doctor` a náhled bez telefonu
- jednotná Live Activity pro obě platformy
- push ze serveru

„V Rustu to dneska nikdo neukáže“ tedy neplatí. Stavět to znovu nemá smysl.

## Kde zůstává díra

1. **Widget a zavřená appka.** V `tauri-plugin-widgets` se klepnutí zapíše do fronty a appka ji vybere, až běží (`WidgetActionCallback.kt`). Nativně se dá přepsat stav widgetu, ale logika appky v Rustu se v tu chvíli nespustí. U časovače to znamená: pauza na widgetu nepřeplánuje koncovou notifikaci, dokud appku neotevřeš.
2. **Jeden stav pro všechny plochy.** Widgety, průběh a notifikace jsou oddělené knihovny s vlastními modely.
3. **Mimo Tauri.** Widgety pro Dioxus a Bevy jsme nenašli (hledání nebylo vyčerpávající).

`liveactivity-rs` má pro Android cestu, jak po klepnutí spustit vlastní službu nebo receiver, a `liveupdate-rs` volá Rust při push zprávě. Část bodu 1 je tedy u průběžné notifikace dosažitelná už dnes. Dá se na tom stavět (licence MIT / Apache).

## Riziko

Konkurence vzniká rychle (většina za poslední rok, část za poslední dva měsíce). Výhoda „jsme první“ neexistuje. Zbývá výhoda „funguje to spolehlivě a jednoduše“.

## Název

`venek`, `venek-core`, `venek-tauri` a `cargo-venek` byly 24. 12. 2026 na crates.io volné, `venek` i na npm. Ochranné známky jsme neprověřovali.
