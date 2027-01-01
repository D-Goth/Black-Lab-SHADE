use crate::ui::Edit;

// [CLC-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CalcError {
    #[error("Calcul incomplet")]
    Unfinished,
    #[error("Division par zéro")]
    Zero,
    #[error("Racine d’un nombre négatif")]
    Root,
    #[error("Résultat hors limites")]
    Range,
}

const DEEP: usize = 60;
const LONG: usize = 200;
const SPACE: char = '\u{a0}';

// [CLC-02]
pub fn key(c: char) -> Option<char> {
    Some(match c {
        '0'..='9' | ',' | '(' | ')' | '%' | '^' | '√' | 'π' | '²' | '+' | '×' | '÷' | '−' => c,
        '.' => ',',
        '*' | 'x' | 'X' => '×',
        '/' | ':' => '÷',
        '-' | '–' => '−',
        'p' | 'P' => 'π',
        'r' | 'R' => '√',
        'e' | 'E' => 'e',
        _ => return None,
    })
}

pub fn clean(t: &str) -> String {
    t.trim().trim_start_matches('=').chars().filter_map(key).take(LONG).collect()
}

// [CLC-03]
struct Parser {
    t: Vec<char>,
    at: usize,
    deep: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.t.get(self.at).copied()
    }

    fn take(&mut self, c: char) -> bool {
        let on = self.peek() == Some(c);
        self.at += on as usize;
        on
    }

    // [CLC-04]
    fn sum(&mut self) -> Result<f64, CalcError> {
        self.deep += 1;
        if self.deep > DEEP {
            return Err(CalcError::Range);
        }
        let mut v = self.product()?.0;
        loop {
            let sign = if self.take('+') {
                1.0
            } else if self.take('−') {
                -1.0
            } else {
                break;
            };
            let (r, percent) = self.product()?;
            v += sign * if percent { v * r } else { r };
        }
        self.deep -= 1;
        Ok(v)
    }

    // [CLC-05]
    fn product(&mut self) -> Result<(f64, bool), CalcError> {
        let (mut v, mut percent) = self.signed()?;
        loop {
            if self.take('÷') {
                let d = self.signed()?.0;
                if d == 0.0 {
                    return Err(CalcError::Zero);
                }
                v /= d;
            } else if self.take('×') || self.peek().is_some_and(|c| matches!(c, '(' | '√' | 'π' | '0'..='9' | ',')) {
                v *= self.signed()?.0;
            } else {
                return Ok((v, percent));
            }
            percent = false;
        }
    }

    // [CLC-06]
    fn signed(&mut self) -> Result<(f64, bool), CalcError> {
        let mut less = false;
        while let Some(c) = self.peek().filter(|c| matches!(c, '−' | '+')) {
            less ^= c == '−';
            self.at += 1;
        }
        let (v, percent) = self.power()?;
        Ok((if less { -v } else { v }, percent))
    }

    fn power(&mut self) -> Result<(f64, bool), CalcError> {
        let (v, percent) = self.marked()?;
        if !self.take('^') {
            return Ok((v, percent));
        }
        self.deep += 1;
        if self.deep > DEEP {
            return Err(CalcError::Range);
        }
        let e = self.signed()?.0;
        self.deep -= 1;
        if v == 0.0 && e < 0.0 {
            return Err(CalcError::Zero);
        }
        let r = v.powf(e);
        if r.is_nan() { Err(CalcError::Root) } else { Ok((r, false)) }
    }

    fn marked(&mut self) -> Result<(f64, bool), CalcError> {
        let (mut v, mut percent) = (self.atom()?, false);
        loop {
            if self.take('²') {
                v *= v;
            } else if self.take('%') {
                v /= 100.0;
                percent = true;
            } else {
                return Ok((v, percent));
            }
        }
    }

    // [CLC-07]
    fn atom(&mut self) -> Result<f64, CalcError> {
        if self.take('π') {
            return Ok(std::f64::consts::PI);
        }
        if self.take('√') {
            self.deep += 1;
            if self.deep > DEEP {
                return Err(CalcError::Range);
            }
            let v = self.atom()?;
            self.deep -= 1;
            return if v < 0.0 { Err(CalcError::Root) } else { Ok(v.sqrt()) };
        }
        if self.take('(') {
            let v = self.sum()?;
            return if self.take(')') || self.peek().is_none() { Ok(v) } else { Err(CalcError::Unfinished) };
        }
        let mut n = String::new();
        while let Some(c) = self.peek().filter(|c| c.is_ascii_digit() || *c == ',') {
            n.push(if c == ',' { '.' } else { c });
            self.at += 1;
        }
        if !n.is_empty() && self.peek() == Some('e') {
            let less = self.t.get(self.at + 1) == Some(&'−');
            let from = self.at + 1 + less as usize;
            let d: String = self.t[from.min(self.t.len())..].iter().take_while(|c| c.is_ascii_digit()).collect();
            if !d.is_empty() {
                self.at = from + d.len();
                n = format!("{n}e{}{d}", if less { "-" } else { "" });
            }
        }
        n.parse().map_err(|_| CalcError::Unfinished)
    }
}

// [CLC-08]
pub fn solve(t: &str) -> Result<f64, CalcError> {
    let mut p = Parser { t: clean(t).chars().collect(), at: 0, deep: 0 };
    let v = p.sum()?;
    if p.peek().is_some() {
        return Err(CalcError::Unfinished);
    }
    if v.is_finite() { Ok(v) } else { Err(CalcError::Range) }
}

// [CLC-09]
pub fn plain(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let size: i32 = format!("{v:e}").split_once('e').and_then(|e| e.1.parse().ok()).unwrap_or(0);
    let trim = |t: String| if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    let t = if (-9..15).contains(&size) {
        trim(format!("{v:.*}", (11 - size).clamp(0, 15) as usize))
    } else {
        let t = format!("{v:.9e}");
        let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
        format!("{}e{e}", trim(m.to_string()))
    };
    if t == "-0" { "0".into() } else { t.replace('-', "−").replace('.', ",") }
}

// [CLC-10]
pub fn pretty(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let (mut i, mut decimals) = (0, false);
    while i < c.len() {
        if !c[i].is_ascii_digit() || decimals {
            decimals = c[i] == ',' || decimals && c[i].is_ascii_digit();
            out.push(c[i]);
            i += 1;
            continue;
        }
        let n = c[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        for j in 0..n {
            if j > 0 && (n - j).is_multiple_of(3) {
                out.push(SPACE);
            }
            out.push(c[i + j]);
        }
        i += n;
    }
    out
}

// [CLC-11]
pub fn quick(t: &str) -> Option<String> {
    let t = t.trim();
    if t.chars().any(|c| !c.is_whitespace() && (key(c).is_none() || c.is_alphabetic() && !matches!(c, 'x' | 'X' | 'π'))) {
        return None;
    }
    let c = clean(t);
    let asks = c.chars().skip(1).any(|c| matches!(c, '+' | '−' | '×' | '÷' | '^' | '%' | '²')) || c.contains('√');
    (asks && c.contains(|c: char| c.is_ascii_digit() || c == 'π')).then(|| solve(&c).ok()).flatten().map(|v| pretty(&plain(v)))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    Put(char),
    Clear,
    Back,
    Sign,
    Equals,
}

// [CLC-12]
#[derive(Debug, Clone, Default)]
pub struct Calc {
    pub edit: Edit,
    pub done: Option<String>,
    pub error: Option<CalcError>,
    pub past: Vec<(String, String)>,
}

impl Calc {
    pub fn set(&mut self, t: &str) {
        (self.edit, self.done, self.error) = (Edit::new(&clean(t)), None, None);
        self.edit.jump(usize::MAX, false);
    }

    // [CLC-13]
    pub fn press(&mut self, p: Press) {
        self.error = None;
        match p {
            Press::Put(c) => {
                let Some(c) = key(c).filter(|_| self.edit.len() < LONG) else { return };
                if self.done.take().is_some() && !matches!(c, '+' | '−' | '×' | '÷' | '^' | '%' | '²') {
                    self.edit = Edit::default();
                }
                self.edit.insert(&c.to_string());
            }
            Press::Clear => self.set(""),
            Press::Back if self.done.is_some() => self.set(""),
            Press::Back => self.edit.erase(true, false),
            Press::Sign => self.sign(),
            Press::Equals => self.equals(),
        }
    }

    // [CLC-14]
    fn sign(&mut self) {
        self.done = None;
        let t: Vec<char> = self.edit.text().chars().collect();
        let n = t.iter().rev().take_while(|c| c.is_ascii_digit() || **c == ',').count();
        let at = t.len() - n;
        let alone = |i: usize| i == 0 || matches!(t[i - 1], '+' | '−' | '×' | '÷' | '^' | '(');
        let mut t = t.clone();
        if at > 0 && t[at - 1] == '−' && alone(at - 1) {
            t.remove(at - 1);
        } else {
            t.insert(at, '−');
        }
        self.edit = Edit::new(&t.into_iter().collect::<String>());
        self.edit.jump(usize::MAX, false);
    }

    // [CLC-15]
    fn equals(&mut self) {
        if self.done.is_some() || self.edit.is_empty() {
            return;
        }
        let t = self.edit.text();
        match solve(&t) {
            Ok(v) => {
                let r = plain(v);
                self.past.insert(0, (t.clone(), r.clone()));
                self.past.truncate(50);
                self.set(&r);
                self.done = Some(t);
            }
            Err(e) => self.error = Some(e),
        }
    }

    pub fn live(&self) -> Option<String> {
        let t = self.edit.text();
        quick(&t).filter(|r| *r != pretty(&t))
    }

    pub fn result(&self) -> Option<String> {
        solve(&self.edit.text()).ok().map(plain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: &str) -> String {
        solve(t).map(plain).unwrap_or_else(|e| e.to_string())
    }

    #[test]
    fn calculs() {
        for (t, r) in [
            ("2+3*4", "14"),
            ("0,1+0,2", "0,3"),
            ("(2+3)x4", "20"),
            ("10/4", "2,5"),
            ("-2^2", "−4"),
            ("(-2)^2", "4"),
            ("2^3^2", "512"),
            ("2^-1", "0,5"),
            ("√9+√(16", "7"),
            ("2π", "6,28318530718"),
            ("2(3+1)", "8"),
            ("5²", "25"),
            ("200+10%", "220"),
            ("200-10%", "180"),
            ("200*10%", "20"),
            ("50%", "0,5"),
            ("1/3", "0,333333333333"),
            ("2/3*3", "2"),
            ("999999999999999", "999999999999999"),
            ("10^20", "1e20"),
            ("1e20*2", "2e20"),
            ("1e-12", "1e−12"),
            ("12 345,5 * 2", "24691"),
            ("5*-3", "−15"),
            ("1-1", "0"),
        ] {
            assert_eq!(s(t), r, "{t}");
        }
    }

    #[test]
    fn erreurs() {
        assert_eq!(solve("1/0"), Err(CalcError::Zero));
        assert_eq!(solve("√(-4)"), Err(CalcError::Root));
        assert_eq!(solve("10^999"), Err(CalcError::Range));
        for t in ["", "2+", "1,2,3", ")", "(", "2)", "×3"] {
            assert_eq!(solve(t), Err(CalcError::Unfinished), "{t}");
        }
        for t in ["(", "√", "−(", "2^"] {
            assert!(solve(&t.repeat(150)).is_err());
        }
    }

    #[test]
    fn lisible() {
        assert_eq!(pretty("1234567,891011"), "1\u{a0}234\u{a0}567,891011");
        assert_eq!(pretty("12×3456"), "12×3\u{a0}456");
        assert_eq!(quick("12*3").as_deref(), Some("36"));
        assert_eq!(quick("2 x 1500").as_deref(), Some("3\u{a0}000"));
        for t in ["", "42", "-5", "notepad++", "7-zip", "e+", "x", "repère", "3 per"] {
            assert_eq!(quick(t), None, "{t}");
        }
    }

    #[test]
    fn touches() {
        let mut c = Calc::default();
        let go = |c: &mut Calc, t: &str| t.chars().for_each(|k| c.press(if k == '=' { Press::Equals } else { Press::Put(k) }));
        go(&mut c, "12*3");
        assert_eq!((c.edit.text().as_str(), c.live().as_deref()), ("12×3", Some("36")));
        go(&mut c, "=");
        assert_eq!((c.edit.text().as_str(), c.done.as_deref()), ("36", Some("12×3")));
        go(&mut c, "+4=");
        assert_eq!(c.edit.text(), "40");
        go(&mut c, "7");
        assert_eq!(c.edit.text(), "7");
        c.press(Press::Sign);
        assert_eq!(c.edit.text(), "−7");
        c.press(Press::Sign);
        go(&mut c, "-2");
        c.press(Press::Sign);
        assert_eq!((c.edit.text().as_str(), c.result().as_deref()), ("7−−2", Some("9")));
        c.press(Press::Sign);
        assert_eq!(c.edit.text(), "7−2");
        c.press(Press::Back);
        go(&mut c, "=");
        assert_eq!((c.error, c.past.len()), (Some(CalcError::Unfinished), 2));
        c.press(Press::Clear);
        assert!(c.edit.is_empty() && c.error.is_none());
    }
}
