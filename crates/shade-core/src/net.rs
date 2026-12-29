use std::net::Ipv4Addr;

use crate::files::fold;

pub const ROOT: &str = "\\\\";
pub const BIN: &str = "::{645FF040-5081-101B-9F08-00AA002F954E}";

// [RES-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Pc,
    Bin,
    Net,
    Host,
    Folder,
}

pub fn spot(p: &str) -> Spot {
    match (p, host(p)) {
        ("", _) => Spot::Pc,
        (BIN, _) => Spot::Bin,
        (ROOT, _) => Spot::Net,
        (_, Some(h)) if p[2..].trim_end_matches('\\') == h => Spot::Host,
        _ => Spot::Folder,
    }
}

// [RES-02]
pub fn host(p: &str) -> Option<&str> {
    p.strip_prefix(ROOT)?.split('\\').next().filter(|h| !matches!(*h, "" | "?" | "."))
}

// [RES-03]
pub fn parent(p: &str) -> Option<String> {
    match spot(p) {
        Spot::Pc => None,
        Spot::Net | Spot::Bin => Some(String::new()),
        Spot::Host => Some(ROOT.into()),
        Spot::Folder => {
            let t = p.trim_end_matches('\\');
            let up = t.rfind('\\').map_or("", |i| &t[..i]);
            Some(if up.len() == 2 && up.ends_with(':') { format!("{up}\\") } else { up.into() })
        }
    }
}

pub fn last(p: &str) -> &str {
    p.trim_end_matches('\\').rsplit('\\').next().unwrap_or(p)
}

// [RES-04]
pub fn crumbs(p: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    let mut at = Some(p.to_string());
    while let Some(p) = at {
        let s = spot(&p);
        let name = match s {
            Spot::Pc => "Ce PC",
            Spot::Net => "Réseau",
            Spot::Bin => "Corbeille",
            _ => last(&p),
        };
        v.push((name.to_string(), p.clone()));
        at = if s == Spot::Net { None } else { parent(&p) };
    }
    v.reverse();
    v
}

// [RES-05]
pub fn typed(t: &str) -> String {
    let t = t.trim().trim_matches('"').trim();
    let low = t.to_ascii_lowercase();
    if matches!(fold(t).as_str(), "reseau" | "réseau") {
        return ROOT.into();
    }
    if matches!(fold(t).as_str(), "corbeille" | "shell:recyclebinfolder") {
        return BIN.into();
    }
    let rest = ["smb://", "file://", "//", ROOT].iter().find(|s| low.starts_with(**s)).map(|s| &t[s.len()..]);
    if let Some(r) = rest {
        if r.starts_with(['?', '.']) {
            return t.into();
        }
        let r = r.replace('/', "\\");
        return match low.starts_with("file:///") {
            true => r.trim_start_matches('\\').into(),
            false => format!("{ROOT}{}", r.trim_matches('\\')),
        };
    }
    let first = t.split(['\\', '/']).next().unwrap_or(t);
    if first.parse::<Ipv4Addr>().is_ok() {
        return format!("{ROOT}{}", t.replace('/', "\\").trim_end_matches('\\'));
    }
    t.into()
}

// [RES-06]
pub fn remember(v: &mut Vec<String>, name: &str) -> bool {
    if name.is_empty() || v.iter().any(|m| fold(m) == fold(name)) {
        return false;
    }
    v.push(name.into());
    if v.len() > 20 {
        v.remove(0);
    }
    true
}

// [RES-07]
pub fn announced(instance: &str) -> Option<String> {
    let n = instance.trim_end_matches('.');
    let n = n.split("._smb._tcp").next().unwrap_or(n);
    let n = n.strip_suffix(".local").unwrap_or(n);
    let ok = !n.is_empty() && n.len() < 64 && n.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
    ok.then(|| n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genre_d_un_chemin() {
        let v = ["", r"\\", r"\\nas", r"\\nas\", r"\\nas\films", r"C:\", r"\\?\C:\a", r"\\.\pipe"].map(spot);
        assert_eq!(v, [Spot::Pc, Spot::Net, Spot::Host, Spot::Host, Spot::Folder, Spot::Folder, Spot::Folder, Spot::Folder]);
        assert_eq!((host(r"\\nas\films\a"), host(r"C:\a"), host(r"\\?\UNC\a")), (Some("nas"), None, None));
    }

    #[test]
    fn dossier_au_dessus() {
        let up = |p| parent(p).unwrap();
        assert_eq!([up(r"\\nas\films\a"), up(r"\\nas\films"), up(r"\\nas"), up(r"\\")], [r"\\nas\films", r"\\nas", r"\\", ""]);
        assert_eq!([up(r"C:\a\b\"), up(r"C:\a"), up(r"C:\")], [r"C:\a", r"C:\", ""]);
        assert_eq!(parent(""), None);
    }

    #[test]
    fn fil_du_chemin() {
        let names = |p| crumbs(p).into_iter().map(|c| c.0).collect::<Vec<_>>();
        assert_eq!(names(r"\\nas\films\a"), ["Réseau", "nas", "films", "a"]);
        assert_eq!(names(r"C:\a"), ["Ce PC", "C:", "a"]);
        assert_eq!((names(""), names(r"\\")), (vec!["Ce PC".to_string()], vec!["Réseau".to_string()]));
    }

    #[test]
    fn page_corbeille() {
        assert_eq!((spot(BIN), parent(BIN).as_deref(), typed("Corbeille")), (Spot::Bin, Some(""), BIN.into()));
        assert_eq!(crumbs(BIN).into_iter().map(|c| c.0).collect::<Vec<_>>(), ["Ce PC", "Corbeille"]);
    }

    #[test]
    fn adresse_saisie() {
        assert_eq!(typed(" \\\\black-lab-nas\\ "), r"\\black-lab-nas");
        assert_eq!(typed("//nas/films/"), r"\\nas\films");
        assert_eq!(typed("smb://nas/films"), r"\\nas\films");
        assert_eq!(typed("192.168.1.164"), r"\\192.168.1.164");
        assert_eq!(typed("192.168.1.164/films"), r"\\192.168.1.164\films");
        assert_eq!(typed("file:///C:/a"), r"C:\a");
        assert_eq!((typed(r"\\"), typed("Réseau"), typed(r"C:\a"), typed(r"\\?\C:\a")), (r"\\".into(), r"\\".into(), r"C:\a".into(), r"\\?\C:\a".into()));
        assert_eq!(typed("sous-dossier"), "sous-dossier");
    }

    #[test]
    fn machines() {
        let mut v = vec!["NAS".to_string()];
        assert!(!remember(&mut v, "nas") && !remember(&mut v, "") && remember(&mut v, "pc"));
        assert_eq!(announced("black-lab-nas._smb._tcp.local"), Some("black-lab-nas".into()));
        assert_eq!(announced("black-lab-nas.local"), Some("black-lab-nas".into()));
        assert_eq!((announced("Mon NAS._smb._tcp.local"), announced("_smb._tcp.local"), announced("")), (None, None, None));
    }
}
