//! `cargo venek new <jméno>`: založí novou appku v tomhle repozitáři.
//! `cargo venek build [jméno...]`: sestaví debug APK.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "Použití:
  cargo venek new <jméno> [--label \"Název appky\"]
  cargo venek build [jméno...]      bez jména sestaví všechny appky";

/// Cesta od kořene repa a šablona. `{dir}`, `{{name}}` a `{{label}}` se doplní.
const FILES: [(&str, &str); 4] = [
    ("examples/{dir}/Cargo.toml", include_str!("../templates/Cargo.toml.tpl")),
    ("examples/{dir}/src/lib.rs", include_str!("../templates/lib.rs.tpl")),
    ("android/{dir}/build.gradle.kts", include_str!("../templates/build.gradle.kts.tpl")),
    (
        "android/{dir}/src/main/AndroidManifest.xml",
        include_str!("../templates/AndroidManifest.xml.tpl"),
    ),
];

/// Jména, která by rozbila Javu, Gradle nebo se pletla s knihovnou.
const RESERVED: &str = "abstract assert boolean break build byte case catch char class const \
    continue core default do double else enum extends final finally float for goto gradle if \
    implements import instanceof int interface long native new package private protected public \
    return short static strictfp super switch synchronized test this throw throws transient try \
    venek void volatile while";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

    let result = match args[..] {
        ["new", name] => create(&root, name, None).map(|()| created(name)),
        ["new", name, "--label", label] => {
            create(&root, name, Some(label)).map(|()| created(name))
        }
        ["build", ref apps @ ..] => build(&root, apps),
        _ => Err(USAGE.to_string()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn created(name: &str) {
    println!(
        "Appka „{name}“ je založená.\n\n\
         Logika a to, co je vidět venku:  examples/{name}/src/lib.rs\n\
         Testy:                           cargo test -p venek-{name}\n\
         Sestavení APK:                   cargo venek build {name}\n\
         Instalace do telefonu:           adb install -r {}",
        apk(name)
    );
}

fn apk(name: &str) -> String {
    format!("android/{name}/build/outputs/apk/debug/{name}-debug.apk")
}

/// Appka je `examples/<jméno>` (balíček `venek-<jméno>`) a `android/<jméno>`.
fn build(root: &Path, wanted: &[&str]) -> Result<(), String> {
    let mut apps: Vec<String> = wanted.iter().map(|name| name.to_string()).collect();
    if apps.is_empty() {
        let entries = fs::read_dir(root.join("examples"))
            .map_err(|error| format!("Nejde přečíst examples/: {error}"))?;
        apps = entries
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        apps.sort();
    }
    for name in &apps {
        if !root.join("android").join(name).join("build.gradle.kts").is_file() {
            return Err(format!("Appka „{name}“ neexistuje (chybí android/{name})."));
        }
    }

    for name in &apps {
        let libs = format!("android/{name}/src/main/jniLibs");
        let package = format!("venek-{name}");
        run(Command::new("cargo").current_dir(root).args([
            "ndk", "-t", "x86_64", "-t", "arm64-v8a", "--platform", "26", "-o", &libs, "build",
            "--release", "-p", &package,
        ]))?;
    }

    let android = root.join("android");
    let gradlew = android.join(if cfg!(windows) { "gradlew.bat" } else { "gradlew" });
    run(Command::new(gradlew)
        .current_dir(&android)
        .args(apps.iter().map(|name| format!(":{name}:assembleDebug")))
        .arg("--console=plain"))?;

    for name in &apps {
        println!("APK: {}", apk(name));
    }
    Ok(())
}

fn run(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().into_owned();
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{program} skončil chybou ({status}).")),
        Err(error) => Err(format!("Nejde spustit {program}: {error}")),
    }
}

fn create(root: &Path, name: &str, label: Option<&str>) -> Result<(), String> {
    check_name(name)?;
    let label = match label {
        Some(label) => label.to_string(),
        None => format!("{}{}", name[..1].to_uppercase(), &name[1..]),
    };
    check_label(&label)?;

    // Nejdřív zkontrolovat, až pak zapisovat: cizí soubory se nepřepisují.
    for folder in ["examples", "android"] {
        let path = root.join(folder).join(name);
        if path.exists() {
            return Err(format!("Složka {folder}/{name} už existuje, nic jsem neměnil."));
        }
    }

    for (path, template) in FILES {
        let path: PathBuf = root.join(path.replace("{dir}", name));
        let label = if path.extension().is_some_and(|e| e == "xml") {
            label.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        } else {
            label.clone()
        };
        let content = template.replace("{{name}}", name).replace("{{label}}", &label);
        let parent = path.parent().expect("každý soubor je v nějaké složce");
        fs::create_dir_all(parent)
            .and_then(|()| fs::write(&path, content))
            .map_err(|error| format!("Nejde zapsat {}: {error}", path.display()))?;
    }
    Ok(())
}

fn check_name(name: &str) -> Result<(), String> {
    let valid = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    if !valid {
        return Err(format!(
            "Jméno „{name}“ nejde použít: jen malá písmena bez diakritiky a číslice, na začátku písmeno."
        ));
    }
    if RESERVED.split_whitespace().any(|word| word == name) {
        return Err(format!("Jméno „{name}“ je vyhrazené, zvol jiné."));
    }
    Ok(())
}

fn check_label(label: &str) -> Result<(), String> {
    // Název jde do Rustu i do manifestu, tyhle znaky by jeden z nich rozbily.
    let bad = label.trim().is_empty()
        || label.starts_with(['@', '?'])
        || label.chars().any(|c| c.is_control() || "\"'\\{}".contains(c));
    if bad {
        return Err("Název nesmí být prázdný, začínat @ nebo ? ani obsahovat \" ' \\ { }.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_all_files_once() {
        let root = std::env::temp_dir().join(format!("cargo-venek-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);

        create(&root, "pokus", Some("Káva & čaj")).unwrap();
        for (path, _) in FILES {
            let text = fs::read_to_string(root.join(path.replace("{dir}", "pokus"))).unwrap();
            assert!(!text.contains("{{"), "nedoplněná šablona: {path}");
        }
        let manifest = fs::read_to_string(root.join("android/pokus/src/main/AndroidManifest.xml"));
        assert!(manifest.unwrap().contains("Káva &amp; čaj"));
        assert!(create(&root, "pokus", None).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn rejects_bad_names_and_labels() {
        for name in ["", "Appka", "1x", "moje-appka", "moje_appka", "new", "venek", "../x", "čaj"] {
            assert!(check_name(name).is_err(), "{name}");
        }
        for label in ["", "@string/x", "a\"b", "a'b"] {
            assert!(check_label(label).is_err(), "{label}");
        }
    }
}
