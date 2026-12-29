use quick_xml::Reader;
use quick_xml::events::Event;

use crate::config::is_web_url;

// [CTR-01]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub on: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Voice {
    pub program: String,
    pub name: String,
    pub level: f32,
    pub muted: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sound {
    pub output: Option<(f32, bool)>,
    pub input: Option<(f32, bool)>,
    pub outputs: Vec<Choice>,
    pub inputs: Vec<Choice>,
    pub voices: Vec<Voice>,
}

// [CTR-07]
pub fn program(stem: &str) -> String {
    let cut = ["-win64-shipping", "-wingdk-shipping", ".x64", "_x64", ".x86"].iter().find(|s| stem.to_ascii_lowercase().ends_with(**s));
    let s = cut.and_then(|c| stem.get(..stem.len() - c.len())).filter(|s| !s.is_empty()).unwrap_or(stem);
    s.chars().take(1).flat_map(char::to_uppercase).chain(s.chars().skip(1)).collect()
}

// [CTR-02]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Wifi {
    pub ssid: String,
    pub profile: String,
    pub signal: u32,
    pub secure: bool,
    pub known: bool,
    pub on: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Paired {
    pub name: String,
    pub on: bool,
    pub battery: Option<u8>,
    pub sound: Option<u128>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Links {
    pub name: String,
    pub online: bool,
    pub address: String,
    pub wifi: Option<bool>,
    pub blue: Option<bool>,
    pub networks: Vec<Wifi>,
    pub blocked: bool,
    pub joining: Option<String>,
    pub failed: Option<String>,
    pub paired: Vec<Paired>,
    pub turning: Option<u128>,
    pub mute: Option<u128>,
}

// [CTR-03]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Note {
    pub id: u32,
    pub sender: String,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub at: u64,
}

// [CTR-04]
pub fn toast(xml: &str) -> Option<(String, String, Option<String>)> {
    let mut r = Reader::from_str(xml);
    let (mut lines, mut link): (Vec<String>, Option<String>) = (Vec::new(), None);
    let (mut depth, mut seen, mut kept) = (0, 0, true);
    let mut now = String::new();
    loop {
        match r.read_event().ok()? {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == b"toast" => {
                let get = |k: &[u8]| {
                    e.attributes().flatten().find(|a| a.key.as_ref() == k).and_then(|a| a.unescape_value().ok()).map(|v| v.into_owned()).unwrap_or_default()
                };
                let to = get(b"launch");
                link = (get(b"activationType") == "protocol" && is_web_url(&to)).then_some(to);
            }
            Event::Start(e) if e.name().as_ref() == b"binding" => {
                seen += 1;
                kept = seen == 1;
            }
            Event::Start(e) if e.name().as_ref() == b"text" && kept => {
                depth = 1;
                now.clear();
                if e.attributes().flatten().any(|a| a.key.as_ref() == b"placement") {
                    depth = 2;
                }
            }
            Event::Text(t) if depth > 0 => now.push_str(&t.decode().ok()?),
            Event::CData(t) if depth > 0 => now.push_str(&String::from_utf8_lossy(&t)),
            Event::GeneralRef(g) if depth > 0 => {
                let name: &[u8] = &g;
                let c = match name {
                    b"amp" => Some('&'),
                    b"lt" => Some('<'),
                    b"gt" => Some('>'),
                    b"quot" => Some('"'),
                    b"apos" => Some('\''),
                    _ => g.resolve_char_ref().ok().flatten(),
                };
                now.extend(c);
            }
            Event::End(e) if e.name().as_ref() == b"text" && depth > 0 => {
                let t = now.split_whitespace().collect::<Vec<_>>().join(" ");
                if depth == 1 && !t.is_empty() && lines.len() < 6 {
                    lines.push(t.chars().take(400).collect());
                }
                depth = 0;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if lines.is_empty() {
        return None;
    }
    let title = lines.remove(0);
    Some((title, lines.join(" "), link))
}

// [CTR-05]
pub fn month(year: i32, month: u32) -> (u32, u32) {
    let days = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let (y, m) = if month < 3 { (year - 1, month + 12) } else { (year, month) };
    let h = (1 + 13 * (m as i32 + 1) / 5 + y + y / 4 - y / 100 + y / 400).rem_euclid(7);
    (((h + 5) % 7) as u32, days)
}

pub fn turn(year: i32, month: u32, by: i32) -> (i32, u32) {
    let n = year * 12 + month as i32 - 1 + by;
    (n.div_euclid(12), n.rem_euclid(12) as u32 + 1)
}

// [CTR-06]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    Open,
    Wpa,
    Wpa2,
    Wpa3,
}

pub fn profile(ssid: &str, key: &str, auth: Auth, tkip: bool) -> Option<String> {
    let esc = |s: &str| quick_xml::escape::escape(s).into_owned();
    let (name, mut cipher, mode) = match auth {
        Auth::Open => ("open", "none", "manual"),
        Auth::Wpa => ("WPAPSK", "AES", "auto"),
        Auth::Wpa2 => ("WPA2PSK", "AES", "auto"),
        Auth::Wpa3 => ("WPA3SAE", "AES", "auto"),
    };
    if tkip && matches!(auth, Auth::Wpa | Auth::Wpa2) {
        cipher = "TKIP";
    }
    let shared = match auth {
        Auth::Open => String::new(),
        _ if !(8..=64).contains(&key.len()) => return None,
        _ => format!("<sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>", esc(key)),
    };
    let s = esc(ssid);
    Some(format!(
        "<?xml version=\"1.0\"?><WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\"><name>{s}</name><SSIDConfig><SSID><name>{s}</name></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>{mode}</connectionMode><MSM><security><authEncryption><authentication>{name}</authentication><encryption>{cipher}</encryption><useOneX>false</useOneX></authEncryption>{shared}</security></MSM></WLANProfile>"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texte_d_une_notification() {
        let x = r#"<toast launch="https://a.fr/?x=1&amp;y=2" activationType="protocol"><visual><binding template="ToastGeneric"><text>Tom &amp; Léa</text><text>Bonjour
            à   tous</text><text placement="attribution">via X</text><image src="a"/></binding><binding template="b"><text>doublon</text></binding></visual><actions><action content="ok" arguments="a"/></actions></toast>"#;
        assert_eq!(toast(x), Some(("Tom & Léa".into(), "Bonjour à tous".into(), Some("https://a.fr/?x=1&y=2".into()))));
        let y = r#"<toast launch="file:///c:/x.exe" activationType="protocol"><visual><binding><text>A</text></binding></visual></toast>"#;
        assert_eq!(toast(y), Some(("A".into(), String::new(), None)));
        assert_eq!(toast("<toast><visual/></toast>"), None);
        assert_eq!(toast("<toast"), None);
    }

    #[test]
    fn nom_d_un_programme() {
        assert_eq!(program("Warframe.x64"), "Warframe");
        assert_eq!(program("jeu-Win64-Shipping"), "Jeu");
        assert_eq!(program("été"), "Été");
        assert_eq!((program(".x64"), program("")), (".x64".into(), String::new()));
    }

    #[test]
    fn calendrier() {
        assert_eq!(month(2026, 12), (1, 31));
        assert_eq!(month(2027, 2), (0, 28));
        assert_eq!(month(2028, 2), (1, 29));
        assert_eq!((turn(2026, 12, 1), turn(2027, 1, -1), turn(2026, 6, -18)), ((2027, 1), (2026, 12), (2024, 12)));
    }

    #[test]
    fn profil_wifi() {
        let p = profile("a<b>&\"", "motdepasse&", Auth::Wpa2, false).unwrap();
        assert!(p.contains("<name>a&lt;b&gt;&amp;&quot;</name>") && p.contains("motdepasse&amp;") && p.contains("WPA2PSK"));
        assert!(profile("x", "court", Auth::Wpa3, false).is_none());
        assert!(!profile("x", "", Auth::Open, false).unwrap().contains("sharedKey"));
    }
}
