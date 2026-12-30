// [SST-01]
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub from: f64,
    pub to: f64,
    pub text: String,
}

// [SST-02]
pub fn decode(b: &[u8]) -> String {
    let wide = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.as_chunks::<2>().0.iter().map(|c| f(*c)).collect::<Vec<_>>());
    match b {
        [0xEF, 0xBB, 0xBF, r @ ..] => String::from_utf8_lossy(r).into_owned(),
        [0xFF, 0xFE, r @ ..] => wide(r, u16::from_le_bytes),
        [0xFE, 0xFF, r @ ..] => wide(r, u16::from_be_bytes),
        _ => match std::str::from_utf8(b) {
            Ok(t) => t.into(),
            Err(_) => b.iter().map(|c| latin(*c)).collect(),
        },
    }
}

fn latin(c: u8) -> char {
    const HIGH: [char; 32] = [
        '€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ',
        'ž', 'Ÿ',
    ];
    if (0x80..0xA0).contains(&c) { HIGH[c as usize - 0x80] } else { c as char }
}

// [SST-03]
fn moment(t: &str) -> Option<f64> {
    let t = t.trim().replace(',', ".");
    let mut s = 0.0;
    for p in t.split(':') {
        s = s * 60.0 + p.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)?;
    }
    Some(s)
}

fn plain(t: &str) -> String {
    let mut out = String::new();
    let mut end = None;
    for (i, c) in t.char_indices() {
        match (end, c) {
            (Some(e), c) if c == e => end = None,
            (Some(_), _) => {}
            (None, '<') if t[i..].contains('>') => end = Some('>'),
            (None, '{') if t[i..].starts_with("{\\") && t[i..].contains('}') => end = Some('}'),
            _ => out.push(c),
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("\\N", "\n")
}

// [SST-04]
pub fn parse(t: &str) -> Vec<Line> {
    let mut v: Vec<Line> = Vec::new();
    let mut open: Option<Line> = None;
    let close = |l: Option<Line>, v: &mut Vec<Line>| {
        if let Some(mut l) = l {
            l.text = plain(l.text.trim_end());
            if !l.text.trim().is_empty() && l.to > l.from {
                v.push(l);
            }
        }
    };
    for l in t.lines() {
        if let Some((a, b)) = l.split_once("-->") {
            close(open.take(), &mut v);
            let to = b.split_whitespace().next().unwrap_or("");
            if let (Some(from), Some(to)) = (moment(a), moment(to)) {
                open = Some(Line { from, to, text: String::new() });
            }
        } else if l.trim().is_empty() {
            close(open.take(), &mut v);
        } else if let Some(o) = &mut open {
            o.text += l.trim();
            o.text.push('\n');
        }
    }
    close(open, &mut v);
    v.sort_by(|a, b| a.from.total_cmp(&b.from));
    v
}

// [SST-05]
pub fn at(v: &[Line], t: f64) -> String {
    let n = v.partition_point(|l| l.from <= t);
    v[n.saturating_sub(12)..n].iter().filter(|l| l.to > t).map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n")
}

// [SST-06]
pub fn belongs(film: &str, sub: &str) -> Option<String> {
    let (stem, ext) = sub.rsplit_once('.')?;
    if !["srt", "vtt"].iter().any(|e| ext.eq_ignore_ascii_case(e)) {
        return None;
    }
    let own = film.rsplit_once('.').map_or(film, |f| f.0).to_lowercase();
    let rest = stem.to_lowercase();
    let rest = rest.strip_prefix(&own)?;
    match rest.trim_start_matches(['.', '_', '-', ' ']) {
        "" => Some("Sous-titres".into()),
        _ if !rest.starts_with(['.', '_', '-', ' ']) => None,
        "fr" | "fre" | "fra" | "french" => Some("Français".into()),
        "en" | "eng" | "english" => Some("Anglais".into()),
        r => Some(r.to_uppercase()),
    }
}

// [SST-07]
pub fn halo(cover: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let run = |src: &[u8], step: usize, len: usize, lines: usize, jump: usize| {
        let mut out = vec![0; src.len()];
        for l in 0..lines {
            for i in 0..len {
                let (a, b) = (i.saturating_sub(r), (i + r + 1).min(len));
                out[l * jump + i * step] = (a..b).map(|j| src[l * jump + j * step]).max().unwrap_or(0);
            }
        }
        out
    };
    if w * h != cover.len() || w == 0 {
        return cover.to_vec();
    }
    run(&run(cover, 1, w, h, w), w, h, w, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt() {
        let v = parse(
            "1\r\n00:00:01,500 --> 00:00:03,000\r\n<i>Bonjour</i>\r\n{\\an8}à tous\r\n\r\n2\r\n00:00:02,000 --> 00:00:04,000 X1:0\r\nA < B\r\n\r\n3\r\nabc --> 1\r\nnon\r\n",
        );
        assert_eq!(v.len(), 2);
        assert_eq!(at(&v, 1.6), "Bonjour\nà tous");
        assert_eq!(at(&v, 2.5), "Bonjour\nà tous\nA < B");
        assert_eq!((at(&v, 0.0), at(&v, 4.0)), (String::new(), String::new()));
    }

    #[test]
    fn vtt() {
        let v = parse("WEBVTT\n\n01:02.000 --> 01:05.500 align:start\nSalut &amp; merci\n");
        assert_eq!(v, [Line { from: 62.0, to: 65.5, text: "Salut & merci".into() }]);
    }

    #[test]
    fn encodages() {
        assert_eq!(decode(b"\xEF\xBB\xBF\xC3\xA9"), "é");
        assert_eq!(decode(b"\xFF\xFE\xE9\x00"), "é");
        assert_eq!(decode(b"c\x9Cur \xE9t\xE9 \x92"), "cœur été ’");
    }

    #[test]
    fn noms() {
        assert_eq!(belongs("Film.mkv", "film.srt").as_deref(), Some("Sous-titres"));
        assert_eq!(belongs("Film.mkv", "Film.fr.srt").as_deref(), Some("Français"));
        assert_eq!(belongs("Film.mkv", "Film 2.srt").as_deref(), Some("2"));
        assert_eq!(belongs("Film.mkv", "Films.srt"), None);
        assert_eq!(belongs("Film.mkv", "Film.txt"), None);
    }

    #[test]
    fn contour() {
        let mut c = vec![0; 49];
        c[24] = 255;
        let h = halo(&c, 7, 7, 1);
        assert_eq!(h.iter().filter(|v| **v == 255).count(), 9);
        assert_eq!((h[24], h[16], h[0]), (255, 255, 0));
    }
}
