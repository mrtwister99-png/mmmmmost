use crate::{Frame, Millis, Surface};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

#[derive(Default, Serialize, Deserialize)]
struct Stored<S> {
    revision: u64,
    #[serde(flatten)]
    state: S,
}

/// Načte stav, provede akci a uloží výsledek. Pod zámkem, atomicky.
///
/// `action` je text akce, nebo `"sync"`. `seen` je revize, kterou uživatel
/// viděl, když klepl; zastaralé klepnutí stav nezmění. `None` znamená, že
/// na revizi nezáleží.
pub fn dispatch<S: Surface>(
    dir: &Path,
    action: &str,
    seen: Option<u64>,
    now: Millis,
) -> io::Result<Frame> {
    let action = match action {
        "sync" => None,
        text => Some(text.parse::<S::Action>().map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidInput, error.to_string())
        })?),
    };

    fs::create_dir_all(dir)?;
    let lock = File::create(dir.join("state.lock"))?;
    exclusive(&lock)?; // uvolní se zavřením souboru

    let path = dir.join("state.json");
    let mut stored: Stored<S> = match fs::read(&path) {
        // Poškozený soubor nesmí appku navždy zablokovat.
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Stored::default(),
        Err(error) => return Err(error),
    };

    if seen.is_none_or(|revision| revision == stored.revision) {
        let new = match action {
            Some(action) => stored.state.reduce(action, now),
            None => stored.state.sync(now),
        };
        if new != stored.state {
            stored = Stored {
                revision: stored.revision + 1,
                state: new,
            };
            let tmp = dir.join("state.tmp");
            let mut file = File::create(&tmp)?;
            file.write_all(&serde_json::to_vec(&stored)?)?;
            file.sync_all()?;
            fs::rename(&tmp, &path)?;
        }
    }

    Ok(Frame {
        revision: stored.revision,
        view: stored.state.view(),
    })
}

/// `File::lock` na Androidu vrací „not supported“, proto tam voláme `flock` sami.
#[cfg(target_os = "android")]
fn exclusive(file: &File) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    // SAFETY: deskriptor patří otevřenému souboru `file`.
    match unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } {
        0 => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

#[cfg(not(target_os = "android"))]
fn exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::View;

    #[derive(Clone, PartialEq, Default, Serialize, Deserialize)]
    struct Counter {
        count: u32,
    }

    impl Surface for Counter {
        type Action = u32;

        fn reduce(&self, add: u32, _now: Millis) -> Self {
            Counter {
                count: self.count + add,
            }
        }

        fn view(&self) -> View {
            View {
                title: self.count.to_string(),
                ..View::default()
            }
        }
    }

    #[test]
    fn state_survives_and_stale_taps_are_ignored() {
        let dir = std::env::temp_dir().join(format!("venek-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let run = |action, seen| dispatch::<Counter>(&dir, action, seen, 0).unwrap();

        assert_eq!(run("5", None).revision, 1);
        assert_eq!(run("1", Some(1)).view.title, "6");
        // druhé klepnutí na stejné tlačítko
        assert_eq!(run("1", Some(1)).view.title, "6");
        // akce, která nic nezmění, nezvedne revizi
        assert_eq!(run("0", None).revision, 2);
        assert_eq!(run("sync", None).view.title, "6");
        assert!(dispatch::<Counter>(&dir, "boom", None, 0).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
