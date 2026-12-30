use shade_core::files::weight;
use shade_win::screen;
use shade_win::sys::reg_text;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::SystemInformation::{ComputerNamePhysicalDnsHostname, GetComputerNameExW};
use windows::core::PWSTR;

use super::mesure::State;

pub type Card = (&'static str, Vec<(String, String)>);

fn read(key: &str, name: &str) -> String {
    reg_text(HKEY_LOCAL_MACHINE, key, name).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn host() -> String {
    let (mut b, mut n) = ([0u16; 256], 256);
    let ok = unsafe { GetComputerNameExW(ComputerNamePhysicalDnsHostname, Some(PWSTR(b.as_mut_ptr())), &mut n) }.is_ok();
    if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
}

fn day(t: &str) -> String {
    match t.split('/').collect::<Vec<_>>().as_slice() {
        [m, d, y] => format!("{d}/{m}/{y}"),
        _ => t.to_string(),
    }
}

// [CPC-01]
pub fn cards(s: &State) -> Vec<Card> {
    let nt = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let bios = "HARDWARE\\DESCRIPTION\\System\\BIOS";
    let build = read(nt, "CurrentBuildNumber");
    let mut name = read(nt, "ProductName");
    if build.parse::<u32>().is_ok_and(|b| b >= 22_000) {
        name = name.replace("Windows 10", "Windows 11");
    }
    let two = |a: &str, b: &str| format!("{} {}", read(bios, a), read(bios, b)).trim().to_string();
    let line = |a: &str, b: String| (a.to_string(), b);
    let mut v: Vec<Card> = vec![
        ("Système", vec![line("Nom", host()), line("Windows", name), line("Version", format!("{}  ·  {build}", read(nt, "DisplayVersion")))]),
        (
            "Matériel",
            vec![
                line("Processeur", s.cpu_name.clone()),
                line("Mémoire", weight(s.mem.total)),
                line("Carte mère", two("BaseBoardManufacturer", "BaseBoardProduct")),
                line("BIOS", format!("{}  ·  {}", read(bios, "BIOSVersion"), day(&read(bios, "BIOSReleaseDate")))),
            ],
        ),
    ];
    let show = |i: usize, m: &screen::Monitor| {
        let (w, h) = m.size();
        line(&format!("Écran {}{}", i + 1, if m.primary { ", principal" } else { "" }), format!("{w} × {h}  ·  {} Hz", screen::refresh(m)))
    };
    let mut view: Vec<(String, String)> = s
        .cards
        .iter()
        .map(|c| line("Carte graphique", if c.total > 256 << 20 { format!("{}  ·  {}", c.name, weight(c.total)) } else { c.name.clone() }))
        .collect();
    view.extend(screen::monitors().iter().enumerate().map(|(i, m)| show(i, m)));
    v.push(("Affichage", view));
    let disk = |d: &super::mesure::Disk| {
        let n = if d.letters.is_empty() { format!("Disque {}", d.index) } else { format!("Disque {} ({})", d.index, d.letters) };
        let t = if d.silent() {
            "ne répond pas".into()
        } else {
            [d.model.clone(), weight(d.size), d.bus.into()].into_iter().filter(|t: &String| !t.is_empty()).collect::<Vec<_>>().join("  ·  ")
        };
        (n, t)
    };
    v.push(("Disques", s.disks.iter().map(disk).collect()));
    v.iter_mut().for_each(|c| c.1.retain(|l| !l.1.trim_matches([' ', '·']).is_empty()));
    v.retain(|c| !c.1.is_empty());
    v
}
