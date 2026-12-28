//! Opt-in per-user .txt registration. Only Windows can assign the default.

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::w;
use winreg::enums::{KEY_READ, KEY_WRITE};
use winreg::transaction::Transaction;
use winreg::types::ToRegValue;
use winreg::{HKCU, RegKey};

const CLASS: &str = r"Software\Classes\rustypad.Text";
const COMMAND: &str = r"Software\Classes\rustypad.Text\shell\open\command";
const CAPS: &str = r"Software\Classes\rustypad.Text\Capabilities";
const OPEN_WITH: &str = r"Software\Classes\.txt\OpenWithProgids";
const APPS: &str = r"Software\RegisteredApplications";
const OWNER: &str = "rustypad.Executable";

fn registration_path(exe: &Path, remove: bool) -> io::Result<PathBuf> {
    let dir = exe.parent().ok_or(ErrorKind::InvalidInput)?;
    if let Some(addon) = dir.parent().filter(|p| p.join("installed.json").is_file()) {
        // A version directory disappears on update. Never advertise a stale junction.
        let current = addon.join(r"current\rustypad.exe");
        // Removal checks the recorded path even if the junction is broken or missing.
        if !remove && current.canonicalize()? != exe.canonicalize()? {
            return Err(ErrorKind::InvalidInput.into());
        }
        return Ok(current);
    }
    Ok(exe.to_owned())
}

fn optional<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// One transaction covers the class, the advertised extension and the application list.
/// A different copy cannot overwrite this registration or uninstall it by accident.
fn update(root: &RegKey, tx: &Transaction, exe: &str, remove: bool) -> io::Result<bool> {
    let open = |path: &str| {
        optional(root.open_subkey_transacted_with_flags(path, tx, KEY_READ | KEY_WRITE))
    };
    if let Some(class) = open(CLASS)? {
        if optional(class.get_raw_value(OWNER))? != Some(exe.to_reg_value()) {
            return if remove {
                Ok(false)
            } else {
                Err(ErrorKind::AlreadyExists.into())
            };
        }
    } else {
        if remove {
            return Ok(false);
        }
        // Do not adopt a pre-existing shared entry, even an identical one.
        for (key, name) in [(APPS, "rustypad"), (OPEN_WITH, "rustypad.Text")] {
            if let Some(key) = open(key)?
                && optional(key.get_raw_value(name))?.is_some()
            {
                return Err(ErrorKind::AlreadyExists.into());
            }
        }
    }
    let command = format!(r#""{exe}" -- "%1""#);
    let icon = format!(r#""{exe}",0"#);
    let entries = [
        (CLASS, OWNER, exe),
        (CLASS, "", "rustypad"),
        (COMMAND, "", command.as_str()),
        (
            r"Software\Classes\rustypad.Text\DefaultIcon",
            "",
            icon.as_str(),
        ),
        (CAPS, "ApplicationName", "rustypad"),
        (CAPS, "ApplicationDescription", "rustypad"),
        (CAPS, "ApplicationIcon", icon.as_str()),
        (
            r"Software\Classes\rustypad.Text\Capabilities\FileAssociations",
            ".txt",
            "rustypad.Text",
        ),
        (OPEN_WITH, "rustypad.Text", ""),
        (APPS, "rustypad", CAPS),
    ];
    for (path, name, value) in entries {
        let key = if remove {
            let Some(key) = open(path)? else { continue };
            key
        } else {
            root.create_subkey_transacted(path, tx)?.0
        };
        match optional(key.get_raw_value(name))? {
            Some(existing) if existing != value.to_reg_value() => {
                if !remove {
                    return Err(ErrorKind::AlreadyExists.into());
                }
            }
            Some(_) if remove => key.delete_value(name)?,
            None if !remove => key.set_value(name, &value)?,
            _ => {}
        }
    }
    if remove {
        // Leave shared keys and any values or subkeys created by others alone.
        for path in [
            COMMAND,
            r"Software\Classes\rustypad.Text\shell\open",
            r"Software\Classes\rustypad.Text\shell",
            r"Software\Classes\rustypad.Text\DefaultIcon",
            r"Software\Classes\rustypad.Text\Capabilities\FileAssociations",
            CAPS,
            CLASS,
        ] {
            if let Some(key) = open(path)? {
                let info = key.query_info()?;
                drop(key);
                if info.sub_keys == 0 && info.values == 0 {
                    root.delete_subkey_transacted(path, tx)?;
                }
            }
        }
    }
    Ok(true)
}

pub(crate) fn isolated() -> bool {
    [crate::settings::CONFIG_DIR_ENV, "RUSTYFILES_CONFIG_DIR"]
        .iter()
        .any(|key| std::env::var_os(key).is_some_and(|s| !s.is_empty()))
}

pub(crate) fn change(remove: bool) -> io::Result<()> {
    if isolated() {
        return if remove {
            Ok(())
        } else {
            Err(ErrorKind::PermissionDenied.into())
        };
    }
    let exe = registration_path(&std::env::current_exe()?, remove)?;
    let exe = exe
        .to_str()
        .filter(|s| remove || !s.contains(['"', '%']))
        .ok_or(ErrorKind::InvalidInput)?;
    let tx = Transaction::new()?;
    if update(HKCU, &tx, exe, remove)? {
        tx.commit()?;
        // SAFETY: SHCNE_ASSOCCHANGED requires two null item pointers.
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    }
    Ok(())
}

pub(crate) fn open_defaults() -> bool {
    // SAFETY: static, null-terminated URI on the Windows UI thread. No user arguments.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("ms-settings:defaultapps?registeredAppUser=rustypad"),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    result.0 as isize > 32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_stale_current_blocks_setup_but_allows_owned_cleanup() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("rustypad-assoc-{}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let exe = dir.join(r"0.1.2\rustypad.exe");
        let current = dir.join(r"current\rustypad.exe");
        std::fs::create_dir(dir.join("0.1.2"))?;
        std::fs::write(&exe, [])?;
        assert_eq!(registration_path(&exe, false)?, exe);
        std::fs::write(dir.join("installed.json"), [])?;
        assert!(registration_path(&exe, false).is_err());
        assert_eq!(registration_path(&exe, true)?, current);
        std::fs::create_dir(dir.join("current"))?;
        std::fs::write(&current, [])?;
        assert!(registration_path(&exe, false).is_err());
        assert_eq!(registration_path(&exe, true)?, current);
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn existing_shared_entries_are_never_adopted() -> io::Result<()> {
        let tx = Transaction::new()?;
        let path = format!(r"Software\rustypad-collision-test-{}", std::process::id());
        let root = HKCU.create_subkey_transacted(path, &tx)?.0;
        for (key, name, value) in [(APPS, "rustypad", CAPS), (OPEN_WITH, "rustypad.Text", "")] {
            let key = root.create_subkey_transacted(key, &tx)?.0;
            key.set_value(name, &value)?;
            assert_eq!(
                update(&root, &tx, "editor", false).unwrap_err().kind(),
                ErrorKind::AlreadyExists
            );
            assert!(!update(&root, &tx, "editor", true)?);
            assert_eq!(key.get_value::<String, _>(name)?, value);
            key.delete_value(name)?;
        }
        tx.rollback()
    }

    #[test]
    fn registration_is_scoped_reversible_and_never_takes_over_another_copy() -> io::Result<()> {
        // No commit: even the synthetic root disappears on rollback.
        let tx = Transaction::new()?;
        let path = format!(r"Software\rustypad-test-{}", std::process::id());
        let root = HKCU.create_subkey_transacted(path, &tx)?.0;
        let exe = r"C:\My Tools\Тест\rustypad.exe";
        assert!(!update(&root, &tx, exe, true)?);
        assert!(update(&root, &tx, exe, false)?);
        assert!(update(&root, &tx, exe, false)?);
        assert!(!update(&root, &tx, "other", true)?);
        assert!(update(&root, &tx, "other", false).is_err());
        let command = root.open_subkey_transacted(COMMAND, &tx)?;
        assert_eq!(
            command.get_value::<String, _>("")?,
            format!(r#""{exe}" -- "%1""#)
        );
        drop(command);
        let apps = root.create_subkey_transacted(APPS, &tx)?.0;
        assert_eq!(apps.get_value::<String, _>("rustypad")?, CAPS);
        apps.set_value("rustypad", &"other")?;
        assert!(update(&root, &tx, exe, true)?);
        assert_eq!(apps.get_value::<String, _>("rustypad")?, "other");
        assert!(optional(root.open_subkey_transacted(CLASS, &tx))?.is_none());
        assert!(!update(&root, &tx, exe, true)?);
        assert!(
            root.open_subkey_transacted(OPEN_WITH, &tx)?
                .get_raw_value("rustypad.Text")
                .is_err()
        );
        tx.rollback()
    }
}
