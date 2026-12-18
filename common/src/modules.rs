//! The registry of the installer's modules: one table that the installer, every module and the tests read.
//!
//! A module's code is `<group letter><role>-<generation><revision>`, like an Intel `i3-8100`:
//! - the letter is the installer's group: `S` shell, `A` apps, `T` Windows tools, `X` system;
//! - the two digits are the module's role (fixed for good: `S10` is always the bar);
//! - the first digit after the dash is the generation (a big redesign), the last two are the revision (raise them by hand whenever the module changes).
//!
//! The installer itself keeps the plain release number (`v0.8.16`).

/// One module of the installer.
pub struct Module {
    /// The row of the installer's list (`ui/catalog.rs`).
    pub id: &'static str,
    /// Every exe of the module, by file name (also the names it has when it is built).
    pub exes: &'static [&'static str],
    /// `S10-101`.
    pub code: &'static str,
}

pub const MODULES: &[Module] = &[
    Module { id: "topbar", exes: &["topbar.exe"], code: "S10-101" },
    Module { id: "reshell", exes: &["reshell.exe"], code: "S11-101" },
    Module { id: "explorer", exes: &["rust-explorer.exe"], code: "S20-101" },
    Module { id: "shell", exes: &["rs-shell.exe"], code: "S21-101" },
    Module { id: "exapp", exes: &[], code: "S22-101" },
    Module { id: "search", exes: &["rs.exe", "rs-launcher.exe"], code: "S30-101" },
    Module { id: "taskmgr", exes: &["Task manager.exe", "rtaskmgr-win32.exe", "rs-du.exe"], code: "A10-101" },
    Module { id: "term", exes: &["rs-term.exe"], code: "A20-101" },
    Module { id: "settings", exes: &["rust-settings.exe"], code: "A30-101" },
    Module { id: "photo", exes: &["photoview.exe"], code: "A40-101" },
    Module { id: "video", exes: &["videoview.exe"], code: "A41-101" },
    Module { id: "disk", exes: &["winrust-disk.exe"], code: "A50-101" },
    Module { id: "notepad", exes: &["rs-notepad.exe"], code: "T10-101" },
    Module { id: "calc", exes: &["rs-calc.exe"], code: "T20-101" },
    Module { id: "regedit", exes: &["rs-regedit.exe"], code: "T30-101" },
    Module { id: "events", exes: &["rs-events.exe"], code: "T40-101" },
    Module { id: "devices", exes: &["rs-devices.exe"], code: "T50-101" },
    Module { id: "diskmgmt", exes: &["rs-diskmgmt.exe", "rs-mmc.exe"], code: "T60-101" },
    Module { id: "debloat", exes: &["debloat.exe"], code: "X10-101" },
    Module { id: "purge", exes: &["purge.exe"], code: "X20-101" },
];

#[must_use]
pub fn by_id(id: &str) -> Option<&'static Module> {
    MODULES.iter().find(|m| m.id == id)
}

#[must_use]
pub fn by_exe(file: &str) -> Option<&'static Module> {
    MODULES.iter().find(|m| m.exes.iter().any(|e| e.eq_ignore_ascii_case(file)))
}

/// The module this process is, by the name of its exe.
#[must_use]
pub fn own() -> Option<&'static Module> {
    let exe = std::env::current_exe().ok()?;
    by_exe(&exe.file_name()?.to_string_lossy())
}

/// `<exe> --version` prints `<exe> <code>` and exits. Called first thing in every module's `main`.
pub fn version_flag() {
    if std::env::args().nth(1).as_deref() != Some("--version") {
        return;
    }
    let exe = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
    let line = format!("{exe} {}\n", own().map_or("unknown", |m| m.code));
    // a window program has no console of its own: borrow the one it was started from
    // SAFETY: AttachConsole takes no pointers; it fails harmlessly when there is no parent console.
    unsafe { windows_sys::Win32::System::Console::AttachConsole(u32::MAX) };
    if let Ok(mut out) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
        let _ = std::io::Write::write_all(&mut out, line.as_bytes());
    } else {
        print!("{line}");
    }
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_its_shape_and_is_used_once() {
        for m in MODULES {
            let b = m.code.as_bytes();
            assert!(b.len() == 7 && b"SATX".contains(&b[0]) && b[1].is_ascii_digit() && b[2].is_ascii_digit() && b[3] == b'-' && b[4..].iter().all(u8::is_ascii_digit), "{}: {}", m.id, m.code);
            assert_eq!(MODULES.iter().filter(|o| o.code == m.code).count(), 1, "{} is used twice", m.code);
            assert_eq!(MODULES.iter().filter(|o| o.id == m.id).count(), 1, "{} is listed twice", m.id);
        }
    }

    #[test]
    fn every_exe_of_the_payload_belongs_to_a_module() {
        for line in include_str!("../../payload.txt").lines().filter(|l| !l.trim_start().starts_with('#') && l.contains('=')) {
            let name = line.split('=').next().unwrap_or_default().trim();
            assert!(by_exe(name).is_some(), "{name} is in payload.txt but in no module");
        }
    }
}
