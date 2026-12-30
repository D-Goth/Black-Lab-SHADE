use shade_core::player::{CLAIMED, Kind};
use shade_win::sys;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW, RegSetKeyValueW};
use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows::core::{HSTRING, Result, w};

const OWN: &str = "Software\\SHADE\\Capabilities";
const LIST: &str = "Software\\RegisteredApplications";
const CLASSES: &str = "Software\\Classes";

fn set(k: &str, n: &str, v: &str) -> Result<()> {
    let b: Vec<u16> = v.encode_utf16().chain([0]).collect();
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &HSTRING::from(n), REG_SZ.0, Some(b.as_ptr().cast()), (b.len() * 2) as u32) }.ok()
}

fn class(k: Kind) -> &'static str {
    if k == Kind::Video { "SHADE.Video" } else { "SHADE.Audio" }
}

fn command() -> String {
    format!("\"{}\" {} \"%1\"", std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default(), super::ORDER)
}

// [LDF-01]
pub fn declared() -> bool {
    sys::reg_text(HKEY_CURRENT_USER, LIST, "SHADE").is_some_and(|v| v == OWN)
}

// [LDF-02]
pub fn declare() -> Result<()> {
    let exe = std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default();
    for (k, n) in [(Kind::Video, "Vidéo"), (Kind::Audio, "Morceau de musique")] {
        let c = format!("{CLASSES}\\{}", class(k));
        set(&c, "", n)?;
        set(&c, "FriendlyTypeName", n)?;
        set(&format!("{c}\\Application"), "ApplicationName", "SHADE")?;
        set(&format!("{c}\\DefaultIcon"), "", &format!("\"{exe}\",0"))?;
        set(&format!("{c}\\shell\\open\\command"), "", &command())?;
    }
    set(OWN, "ApplicationName", "SHADE")?;
    set(OWN, "ApplicationDescription", "Lecteur vidéo et audio de SHADE")?;
    for (e, k) in CLAIMED {
        set(&format!("{OWN}\\FileAssociations"), &format!(".{e}"), class(k))?;
        set(&format!("{CLASSES}\\.{e}\\OpenWithProgids"), class(k), "")?;
    }
    set(LIST, "SHADE", OWN)?;
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    Ok(())
}

// [LDF-03]
pub fn withdraw() {
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(LIST), w!("SHADE"));
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(OWN));
        for (e, k) in CLAIMED {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(format!("{CLASSES}\\.{e}\\OpenWithProgids")), &HSTRING::from(class(k)));
        }
        for k in [Kind::Video, Kind::Audio] {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(format!("{CLASSES}\\{}", class(k))));
        }
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}

// [LDF-04]
pub fn repair() {
    let now = sys::reg_text(HKEY_CURRENT_USER, &format!("{CLASSES}\\SHADE.Video\\shell\\open\\command"), "");
    if declared() && now.is_none_or(|c| c != command()) {
        let _ = declare();
    }
}

// [LDF-05]
pub fn choose() {
    match declare() {
        Ok(()) => sys::open("ms-settings:defaultapps?registeredAppUser=SHADE"),
        Err(e) => sys::alert(&format!("SHADE n’a pas pu se déclarer auprès de Windows.\n\n{}", e.message())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declaration_reversible() {
        if declared() {
            return;
        }
        declare().unwrap();
        assert!(declared());
        assert_eq!(sys::reg_text(HKEY_CURRENT_USER, &format!("{OWN}\\FileAssociations"), ".mkv").as_deref(), Some("SHADE.Video"));
        withdraw();
        assert!(!declared());
        assert!(sys::reg_text(HKEY_CURRENT_USER, &format!("{CLASSES}\\SHADE.Video"), "").is_none());
    }
}
