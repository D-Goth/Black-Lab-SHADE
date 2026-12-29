use std::collections::HashSet;

use crate::files::{extension, fold};

// [JET-01]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gone {
    pub size: u64,
    pub time: u64,
    pub from: String,
}

// [JET-02]
pub fn read(b: &[u8]) -> Option<Gone> {
    let long = |at: usize| b.get(at..at + 8).and_then(|v| v.try_into().ok()).map(u64::from_le_bytes);
    let (size, time) = (long(8)?, long(16)?);
    let raw = match long(0)? {
        1 => b.get(24..)?,
        2 => {
            let n = u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize;
            b.get(28..28 + n.checked_mul(2).filter(|n| *n < 1 << 17)?)?
        }
        _ => return None,
    };
    let v: Vec<u16> = raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
    let from = String::from_utf16(&v).ok()?;
    let ok = from.len() > 3 && from.as_bytes()[1] == b':' && from.as_bytes()[2] == b'\\' && !from.split('\\').any(|s| s == "..");
    ok.then_some(Gone { size, time, from })
}

// [JET-03]
pub fn label(name: &str, dir: bool, used: &mut HashSet<String>) -> String {
    let e = if dir { "" } else { extension(name) };
    let (stem, end) = if e.is_empty() { (name, String::new()) } else { (&name[..name.len() - e.len() - 1], format!(".{e}")) };
    let free = (1..).map(|i| if i == 1 { name.to_string() } else { format!("{stem} ({i}){end}") }).find(|n| used.insert(fold(n)));
    free.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(v: u64, from: &str) -> Vec<u8> {
        let mut b: Vec<u8> = [v, 42, 7].iter().flat_map(|n| n.to_le_bytes()).collect();
        let w: Vec<u16> = from.encode_utf16().chain([0]).collect();
        if v == 2 {
            b.extend((w.len() as u32).to_le_bytes());
        }
        b.extend(w.iter().flat_map(|c| c.to_le_bytes()));
        if v == 1 {
            b.resize(544, 0);
        }
        b
    }

    #[test]
    fn fiche_de_la_corbeille() {
        let want = Some(Gone { size: 42, time: 7, from: "C:\\été\\a.txt".into() });
        assert_eq!((read(&note(1, "C:\\été\\a.txt")), read(&note(2, "C:\\été\\a.txt"))), (want.clone(), want));
    }

    #[test]
    fn fiche_abimee() {
        let b = note(2, "C:\\été\\a.txt");
        assert!((0..b.len()).all(|n| read(&b[..n]).is_none()));
        assert_eq!((read(&note(3, "C:\\a")), read(&note(2, "a.txt")), read(&note(2, "C:\\a\\..\\b"))), (None, None, None));
        let mut b = note(2, "C:\\a.txt");
        b[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(read(&b), None);
    }

    #[test]
    fn noms_en_double() {
        let mut u = HashSet::new();
        let v = [("a.txt", false), ("A.txt", false), ("a.txt", false), ("a.txt", true)].map(|(n, d)| label(n, d, &mut u));
        assert_eq!(v, ["a.txt", "A (2).txt", "a (3).txt", "a.txt (2)"]);
    }
}
