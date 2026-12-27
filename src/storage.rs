//! Portable settings, with one known-good backup. Never log chat, handles or server payloads.
use crate::model::Config;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use windows::{Win32::System::Registry::*, core::w};

fn dir() -> io::Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("APPDATA").ok_or(io::ErrorKind::NotFound)?)
            .join("TikChat Native"),
    )
}
fn read(path: &Path) -> io::Result<Config> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 1024 * 1024 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let value: serde_json::Value = serde_json::from_slice(&bytes)?;
    if !value["width"].is_number() || !value["height"].is_number() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(Config::normalized(serde_json::from_value(value)?))
}
fn write(path: &Path, cfg: &Config) -> io::Result<()> {
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create(&temp)?;
    f.write_all(&serde_json::to_vec_pretty(cfg)?)?;
    f.sync_all()?;
    drop(f);
    fs::rename(temp, path)
}
impl Config {
    pub fn load() -> (Self, bool) {
        let Ok(dir) = dir() else {
            return (Self::default(), false);
        };
        Self::from_dir(&dir)
    }
    fn from_dir(dir: &Path) -> (Self, bool) {
        let p = dir.join("settings-v1.json");
        let backup = dir.join("settings-v1.bak");
        if let Ok(c) = read(&p) {
            return (c, false);
        }
        let recover = p.exists() || backup.exists();
        if let Ok(c) = read(&backup) {
            return (c, true);
        }
        if let Ok(c) = read(&dir.join("settings.json")) {
            return (c, recover);
        }
        if let Some(root) = dir.parent() {
            for name in ["tikchat-overlay", "TikChat Overlay"] {
                if let Ok(c) = read(&root.join(name).join("settings.json")) {
                    return (c, recover);
                }
            }
        }
        (Self::default(), recover)
    }
    pub fn save(&self) -> io::Result<()> {
        self.save_to(&dir()?)
    }
    fn save_to(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let main = dir.join("settings-v1.json");
        let backup = dir.join("settings-v1.bak");
        if let Ok(old) = read(&main) {
            if serde_json::to_vec(&old)? == serde_json::to_vec(self)? && backup.is_file() {
                return Ok(());
            }
            write(&backup, &old)?;
        } else if !backup.is_file() {
            write(&backup, self)?
        }
        write(&main, self)
    }
    pub fn import(path: &Path) -> io::Result<Self> {
        let mut c = read(path)?;
        // An imported profile cannot initiate network activity or play audio on its own.
        for k in [
            crate::options::Flag::AutoConnect,
            crate::options::Flag::Sound,
            crate::options::Flag::AutoPreset,
        ] {
            c.extra.set(k, false)
        }
        Ok(c)
    }
    pub fn export(&self, path: &Path) -> io::Result<()> {
        write(path, self)
    }
}
pub fn log(code: &'static str) {
    if cfg!(test) {
        return;
    }
    let Ok(dir) = dir() else { return };
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("diagnostics.log");
    let reset = path.metadata().is_ok_and(|m| m.len() >= 64 * 1024 - 128);
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(reset)
        .append(!reset)
        .open(path)
    {
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let _ = writeln!(
            file,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {}",
            t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, code
        );
    }
}
const RUN: windows::core::PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: windows::core::PCWSTR = w!("TikChat Native");
fn startup_command() -> Option<Vec<u16>> {
    let path = std::env::current_exe().ok()?;
    Some(format!("\"{}\"\0", path.display()).encode_utf16().collect())
}
pub fn startup() -> bool {
    let Some(expected) = startup_command() else {
        return false;
    };
    let mut actual = vec![0u16; expected.len() + 1];
    let mut bytes = (actual.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            None,
            Some(actual.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    rc.is_ok() && actual.get(..bytes as usize / 2) == Some(expected.as_slice())
}
pub fn set_startup(enabled: bool) -> bool {
    if cfg!(test) {
        return false;
    }
    unsafe {
        if enabled {
            let Some(wide) = startup_command() else {
                return false;
            };
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ.0,
                Some(wide.as_ptr().cast()),
                (wide.len() * 2) as u32,
            )
            .is_ok()
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME).is_ok()
        }
    }
}
#[test]
fn recover_profile() {
    let root = std::env::temp_dir().join(format!("tikchat-check-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let mut cfg = Config {
        game_font: 19,
        ..Default::default()
    };
    cfg.save_to(&root).unwrap();
    cfg.game_font = 23;
    cfg.save_to(&root).unwrap();
    assert_eq!(Config::from_dir(&root).0.game_font, 23);
    let file = root.join("settings-v1.json");
    fs::write(&file, b"{").unwrap();
    let (old, recovered) = Config::from_dir(&root);
    assert!(recovered);
    assert_eq!(old.game_font, 19);
    assert!(Config::import(&file).is_err());
    cfg.extra.set(crate::options::Flag::AutoConnect, true);
    cfg.export(&file).unwrap();
    let copy = Config::import(&file).unwrap();
    assert_eq!(copy.game_font, 23);
    assert!(!copy.extra.on(crate::options::Flag::AutoConnect));
    fs::remove_file(file).unwrap();
    fs::remove_file(root.join("settings-v1.bak")).unwrap();
    fs::remove_dir(&root).unwrap();
}
