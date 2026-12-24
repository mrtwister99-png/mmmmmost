use crate::{Action, Millis, State, reduce};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

/// Načte stav, provede akci a uloží výsledek. Pod zámkem, atomicky.
pub fn dispatch(dir: &Path, action: Action, seen: Option<u64>, now: Millis) -> io::Result<State> {
    fs::create_dir_all(dir)?;
    let lock = File::create(dir.join("state.lock"))?;
    exclusive(&lock)?; // uvolní se zavřením souboru

    let path = dir.join("state.json");
    let old = match fs::read(&path) {
        // Poškozený soubor nesmí appku navždy zablokovat.
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => State::default(),
        Err(error) => return Err(error),
    };

    let new = reduce(old, action, seen, now);
    if new != old {
        let tmp = dir.join("state.tmp");
        let mut file = File::create(&tmp)?;
        file.write_all(&serde_json::to_vec(&new)?)?;
        file.sync_all()?;
        fs::rename(&tmp, &path)?;
    }
    Ok(new)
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
    use crate::Timer;

    #[test]
    fn state_survives_between_calls() {
        let dir = std::env::temp_dir().join(format!("venek-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        dispatch(&dir, Action::Start { minutes: 1 }, None, 0).unwrap();
        let paused = dispatch(&dir, Action::Pause, Some(1), 1_000).unwrap();
        let read = dispatch(&dir, Action::Sync, None, 500_000).unwrap();

        assert_eq!(paused.timer, Timer::Paused { remaining: 59_000 });
        assert_eq!(read, paused);
        fs::remove_dir_all(&dir).unwrap();
    }
}
