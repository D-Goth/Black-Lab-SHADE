use quick_xml::Reader;
use quick_xml::events::Event;
use serde::Deserialize;
use thiserror::Error;

use crate::config::is_web_url;

// [FLX-01]
#[derive(Debug, Error)]
pub enum FeedError {
    #[error("flux XML illisible : {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("réponse JSON illisible : {0}")]
    Json(#[from] serde_json::Error),
    #[error("réponse vide")]
    Empty,
}

// [FLX-02]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headline {
    pub source: String,
    pub title: String,
    pub link: Option<String>,
}

// [FLX-03]
pub fn parse_feed(xml: &[u8], limit: usize) -> Result<Vec<Headline>, FeedError> {
    let mut rd = Reader::from_reader(xml);
    rd.config_mut().check_end_names = false;
    let (mut buf, mut path, mut text) = (Vec::new(), Vec::<String>::new(), String::new());
    let (mut source, mut out) = (String::new(), Vec::new());
    let (mut title, mut link) = (String::new(), String::new());
    loop {
        match rd.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let n = local(e.local_name().as_ref());
                if is_item(&n) {
                    title.clear();
                    link.clear();
                }
                if n == "link" {
                    atom_link(&e, &mut link);
                }
                path.push(n);
                text.clear();
            }
            Event::Empty(e) => {
                if local(e.local_name().as_ref()) == "link" && path.iter().any(|p| is_item(p)) {
                    atom_link(&e, &mut link);
                }
            }
            Event::Text(t) => text.push_str(&String::from_utf8_lossy(&t)),
            Event::CData(t) => text.push_str(&String::from_utf8_lossy(&t)),
            Event::GeneralRef(r) => {
                text.push('&');
                text.push_str(&String::from_utf8_lossy(&r));
                text.push(';');
            }
            Event::End(e) => {
                let n = local(e.local_name().as_ref());
                path.pop();
                let parent = path.last().map(String::as_str).unwrap_or("");
                if n == "title" && is_item(parent) {
                    title = clean(&text);
                } else if n == "title" && matches!(parent, "channel" | "feed") {
                    source = clean(&text);
                } else if n == "link" && is_item(parent) && link.is_empty() {
                    link = unescape(text.trim());
                } else if is_item(&n) && !title.is_empty() {
                    out.push(Headline { source: source.clone(), title: std::mem::take(&mut title), link: is_web_url(&link).then(|| link.clone()) });
                    if out.len() >= limit {
                        break;
                    }
                }
                text.clear();
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    if out.is_empty() { Err(FeedError::Empty) } else { Ok(out) }
}

fn local(n: &[u8]) -> String {
    String::from_utf8_lossy(n).to_ascii_lowercase()
}

fn is_item(n: &str) -> bool {
    matches!(n, "item" | "entry")
}

fn atom_link(e: &quick_xml::events::BytesStart, link: &mut String) {
    let get = |k: &str| e.try_get_attribute(k).ok().flatten().and_then(|a| a.unescape_value().ok().map(|v| v.into_owned()));
    if let Some(h) = get("href")
        && (link.is_empty() || get("rel").as_deref() == Some("alternate"))
    {
        *link = h;
    }
}

// [FLX-04]
pub fn clean(s: &str) -> String {
    let (mut t, mut tag) = (String::new(), false);
    let s = unescape(&unescape(s));
    for c in s.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            c if !tag => t.push(if c.is_whitespace() || c.is_control() { ' ' } else { c }),
            _ => {}
        }
    }
    t.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").chars().take(300).collect()
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.char_indices().take(10).find(|(_, c)| *c == ';').map(|(e, _)| e);
        let known = end.and_then(|e| {
            let n = &rest[1..e];
            let c = match n {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" | "rsquo" | "lsquo" => '’',
                "nbsp" => ' ',
                "eacute" => 'é',
                "egrave" => 'è',
                "agrave" => 'à',
                "hellip" => '…',
                _ => {
                    let d = n.strip_prefix('#')?;
                    let v = match d.strip_prefix(['x', 'X']) {
                        Some(h) => u32::from_str_radix(h, 16).ok()?,
                        None => d.parse().ok()?,
                    };
                    char::from_u32(v)?
                }
            };
            Some((c, e))
        });
        match known {
            Some((c, e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

// [FLX-05]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Partly,
    Cloud,
    Fog,
    Rain,
    Snow,
    Storm,
}

impl Sky {
    pub fn from_wmo(c: u8) -> Self {
        match c {
            0 | 1 => Sky::Clear,
            2 => Sky::Partly,
            3 => Sky::Cloud,
            45 | 48 => Sky::Fog,
            71..=77 | 85 | 86 => Sky::Snow,
            95..=99 => Sky::Storm,
            51..=67 | 80..=82 => Sky::Rain,
            _ => Sky::Cloud,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Sky::Clear => "Dégagé",
            Sky::Partly => "Éclaircies",
            Sky::Cloud => "Nuageux",
            Sky::Fog => "Brouillard",
            Sky::Rain => "Pluie",
            Sky::Snow => "Neige",
            Sky::Storm => "Orage",
        }
    }
}

// [FLX-06]
#[derive(Debug, Clone, PartialEq)]
pub struct Forecast {
    pub now: f32,
    pub sky: Sky,
    pub days: Vec<(String, f32, f32, Sky)>,
}

#[derive(Deserialize)]
struct Geo {
    #[serde(default)]
    results: Vec<Place>,
}

// [FLX-07]
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Place {
    pub latitude: f64,
    pub longitude: f64,
    pub name: String,
    #[serde(default)]
    pub timezone: String,
}

pub fn parse_place(json: &[u8]) -> Result<Place, FeedError> {
    serde_json::from_slice::<Geo>(json)?.results.into_iter().next().ok_or(FeedError::Empty)
}

#[derive(Deserialize)]
struct Meteo {
    current: MeteoNow,
    daily: MeteoDays,
}

#[derive(Deserialize)]
struct MeteoNow {
    temperature_2m: f32,
    weather_code: u8,
}

#[derive(Deserialize)]
struct MeteoDays {
    time: Vec<String>,
    weather_code: Vec<u8>,
    temperature_2m_max: Vec<f32>,
    temperature_2m_min: Vec<f32>,
}

// [FLX-08]
pub fn parse_forecast(json: &[u8]) -> Result<Forecast, FeedError> {
    let m: Meteo = serde_json::from_slice(json)?;
    let d = m.daily;
    let days = d
        .time
        .iter()
        .zip(d.weather_code)
        .zip(d.temperature_2m_max.iter().zip(d.temperature_2m_min))
        .skip(1)
        .take(4)
        .map(|((t, c), (hi, lo))| (weekday(t).to_string(), *hi, lo, Sky::from_wmo(c)))
        .collect();
    Ok(Forecast { now: m.current.temperature_2m, sky: Sky::from_wmo(m.current.weather_code), days })
}

// [FLX-09]
fn weekday(iso: &str) -> &'static str {
    let mut p = iso.split('-').filter_map(|v| v.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d)) = (p.next(), p.next(), p.next()) else { return "?" };
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let Some(k) = usize::try_from(m - 1).ok().and_then(|i| t.get(i)) else { return "?" };
    let y = if m < 3 { y - 1 } else { y };
    ["Dim.", "Lun.", "Mar.", "Mer.", "Jeu.", "Ven.", "Sam."][(y + y / 4 - y / 100 + y / 400 + k + d).rem_euclid(7) as usize]
}

// [FLX-10]
#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    pub symbol: String,
    pub price: f64,
    pub change: f64,
    pub currency: String,
    pub trend: Vec<f32>,
}

#[derive(Deserialize)]
struct Chart {
    chart: ChartBody,
}

#[derive(Deserialize)]
struct ChartBody {
    result: Option<Vec<ChartResult>>,
}

#[derive(Deserialize)]
struct ChartResult {
    meta: ChartMeta,
    indicators: Indicators,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChartMeta {
    symbol: String,
    #[serde(default)]
    currency: Option<String>,
    regular_market_price: f64,
    #[serde(default)]
    chart_previous_close: Option<f64>,
}

#[derive(Deserialize)]
struct Indicators {
    #[serde(default)]
    quote: Vec<Closes>,
}

#[derive(Deserialize)]
struct Closes {
    #[serde(default)]
    close: Vec<Option<f32>>,
}

// [FLX-11]
pub fn parse_quote(json: &[u8]) -> Result<Quote, FeedError> {
    let c: Chart = serde_json::from_slice(json)?;
    let r = c.chart.result.and_then(|r| r.into_iter().next()).ok_or(FeedError::Empty)?;
    let base = r.meta.chart_previous_close.filter(|b| *b > 0.0).unwrap_or(r.meta.regular_market_price);
    Ok(Quote {
        change: if base > 0.0 { (r.meta.regular_market_price / base - 1.0) * 100.0 } else { 0.0 },
        symbol: crate::config::from_symbol(&r.meta.symbol),
        price: r.meta.regular_market_price,
        currency: r.meta.currency.unwrap_or_default(),
        trend: r.indicators.quote.into_iter().next().map(|q| q.close.into_iter().flatten().collect()).unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rss_et_atom() {
        let rss = r#"<?xml version="1.0"?><rss><channel><title>Le Lab</title><link>https://x.fr</link>
          <item><title><![CDATA[Un <b>titre</b> &amp; l&#8217;autre]]></title><link>https://x.fr/1</link></item>
          <item><title>Caf&#233; &amp; th&#xe9;</title><link>javascript:alert(1)</link></item></channel></rss>"#;
        let h = parse_feed(rss.as_bytes(), 10).unwrap();
        assert_eq!((h[0].source.as_str(), h[0].title.as_str()), ("Le Lab", "Un titre & l’autre"));
        assert_eq!(h[0].link.as_deref(), Some("https://x.fr/1"));
        assert_eq!((h[1].title.as_str(), &h[1].link), ("Café & thé", &None));
        let atom = r#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Atome</title><entry><title>A</title>
          <link rel="self" href="https://a.fr/self"/><link rel="alternate" href="https://a.fr/a"/></entry></feed>"#;
        let h = parse_feed(atom.as_bytes(), 10).unwrap();
        assert_eq!((h[0].source.as_str(), h[0].link.as_deref()), ("Atome", Some("https://a.fr/a")));
        assert!(parse_feed(b"<html><body>non</body></html>", 5).is_err());
    }

    #[test]
    fn meteo() {
        let j = br#"{"current":{"temperature_2m":9.6,"weather_code":3},"daily":{"time":["2026-12-28","2026-12-29","2026-12-30"],
          "weather_code":[3,61,71],"temperature_2m_max":[10.0,12.0,4.0],"temperature_2m_min":[2.0,5.0,-1.0]}}"#;
        let f = parse_forecast(j).unwrap();
        assert_eq!(f.days[0], ("Mar.".into(), 12.0, 5.0, Sky::Rain));
        assert_eq!(f.sky, Sky::Cloud);
        assert!(parse_place(br#"{"generationtime_ms":1.0}"#).is_err());
    }

    #[test]
    fn cours() {
        let j = br#"{"chart":{"result":[{"meta":{"symbol":"^FCHI","currency":"EUR","regularMarketPrice":101.0,"chartPreviousClose":100.0},
          "indicators":{"quote":[{"close":[99.0,null,101.0]}]}}],"error":null}}"#;
        let q = parse_quote(j).unwrap();
        assert!((q.change - 1.0).abs() < 1e-9 && q.trend.len() == 2);
        assert!(parse_quote(br#"{"chart":{"result":null,"error":{"code":"Not Found"}}}"#).is_err());
    }
}
