//! Update check against this repo's GitHub releases (tags vX.Y.Z). Uses curl.exe, which ships with Windows 10 1803+.
use crate::dialog;
use common::{t, Settings};
use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

fn curl(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("curl.exe").arg("-sfL").args(args).creation_flags(0x0800_0000 /* no window */).output().ok()?;
    out.status.success().then_some(out.stdout)
}

/// "v2.1.0" or "v2.1.0-beta" -> (2, 1, 0)
fn version(tag: &str) -> Option<(u32, u32, u32)> {
    let mut p = tag.trim_start_matches('v').split('-').next()?.split('.').map(|x| x.parse().ok());
    Some((p.next()??, p.next()??, p.next()??))
}

struct Update { version: String, url: String, file: String }

/// The newest release that is newer than us, if any (gives up after 4 s, e.g. offline)
fn latest() -> Option<Update> {
    let api = format!("https://api.github.com/repos/{}/releases?per_page=30", common::REPO);
    let list: Value = serde_json::from_slice(&curl(&["--max-time", "4", "-H", "Accept: application/vnd.github+json", &api])?).ok()?;
    list.as_array()?
        .iter()
        .filter(|r| r["draft"] != true && r["prerelease"] != true)
        .filter_map(|r| {
            let tag = r["tag_name"].as_str()?;
            let setup = r["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(".exe")))?;
            Some((version(tag)?, Update {
                version: tag.trim_start_matches('v').to_string(),
                url: setup["browser_download_url"].as_str()?.to_string(),
                file: setup["name"].as_str()?.to_string(),
            }))
        })
        .filter(|(v, _)| Some(*v) > version(common::VERSION))
        .max_by_key(|(v, _)| *v)
        .map(|(_, u)| u)
}

/// Offers a newer release once per version; on yes downloads its setup and starts it.
/// True when PlayGTAVI should quit so the setup can replace it.
pub fn offer() -> bool {
    let Some(u) = latest() else { return false };
    let mut s = Settings::load();
    if s.skip_update == u.version { return false; }
    let (instruction, text) = if common::is_tr() {
        (format!("FaithfulVI Aero {} çıktı", u.version),
         format!("Sizdeki sürüm: {}. Şimdi yüklensin mi? Kurulum bitince oyunu yeniden başlatın.\nBu sürümü atlamak için Atla'yı seçin.", common::VERSION))
    } else {
        (format!("FaithfulVI Aero {} is out", u.version),
         format!("You have {}. Install it now? Start the game again once it's installed.\nChoose Skip to skip this version.", common::VERSION))
    };
    let answer = dialog::ask_now(dialog::Ask { instruction: &instruction, text: &text, yes: t("Install", "Yükle"), no: t("Skip", "Atla"), default_no: false });
    match answer {
        Some(true) => {}
        Some(false) => { s.skip_update = u.version; let _ = s.save(); return false; }
        None => return false,  // closed: ask again next time
    }
    let path = std::env::temp_dir().join(&u.file);
    let got = curl(&["--max-time", "600", "-o", &path.to_string_lossy(), &u.url]).is_some() && Path::new(&path).exists();
    if got && Command::new(&path).spawn().is_ok() { return true; }
    dialog::ask_now(dialog::Ask {
        instruction: t("The update couldn't be downloaded", "Güncelleme indirilemedi"),
        text: t("The game starts with the current version.", "Oyun mevcut sürümle başlıyor."),
        yes: t("OK", "Tamam"), no: "", default_no: false,
    });
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions() {
        assert_eq!(super::version("v2.1.0-beta"), Some((2, 1, 0)));
        assert_eq!(super::version("v2.0.1"), Some((2, 0, 1)));
        assert_eq!(super::version("v2.x"), None);
        assert!(super::version("v2.0.10") > super::version("v2.0.9"));
    }
}
