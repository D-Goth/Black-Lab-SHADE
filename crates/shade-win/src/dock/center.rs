use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use shade_core::assist::ago;
use shade_core::center::{Links, Note, Sound, month, turn};
use shade_core::dock::{Along, Side};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::Box2;
use shade_win::links::{self, Joining, Turning};
use shade_win::notes::{Notes, Reading};
use shade_win::panel::{Panel, Skin};
use shade_win::{assist, mixer};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

use super::app::{Dock, Then, WAKE};
use super::apps::path_of;

const W: f32 = 372.0;

// [CEN-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Sound,
    Net,
    Blue,
    Notes,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Slide {
    Output,
    Input,
    Voice(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Press {
    Tab(Page),
    Slide(Slide),
    Mute(Slide),
    Device(String),
    Wifi,
    Blue,
    Turn(u128, bool),
    Join(String, bool),
    Leave,
    Settings(&'static str),
    Note(usize),
    Drop(u32),
    Clear,
    Month(i32),
    More,
}

// [CEN-02]
enum Order {
    Look(Option<Page>),
    Level(Slide, f32),
    Mute(Slide),
    Device(String),
    Power(bool),
    Turn(u128, bool),
    Join(String, Option<String>),
    Leave,
    Drop(Option<u32>),
}

enum News {
    Sound(Sound),
    Links(Links),
    Notes(Vec<Note>),
    Denied,
}

// [CEN-03]
enum Line {
    Title(&'static str, Option<(&'static str, Press)>),
    Text(String),
    Level { icon: &'static str, name: String, at: f32, muted: bool, what: Slide },
    Choice { icon: &'static str, name: String, hint: String, on: bool, press: Option<Press> },
    Switch { icon: &'static str, name: &'static str, hint: String, on: bool, press: Press },
    Note(usize),
    Calendar,
}

impl Line {
    fn height(&self) -> f32 {
        match self {
            Line::Title(..) => 34.0,
            Line::Text(_) => 40.0,
            Line::Level { .. } => 50.0,
            Line::Choice { .. } => 36.0,
            Line::Switch { .. } => 52.0,
            Line::Note(_) => 92.0,
            Line::Calendar => 226.0,
        }
    }
}

// [CEN-04]
pub struct Center {
    pub panel: Panel,
    pub page: Option<Page>,
    pub hits: Vec<(Box2, Press)>,
    pub over: Option<usize>,
    pub slide: Option<(Slide, Box2)>,
    pub scroll: f32,
    room: f32,
    month: i32,
    more: bool,
    sound: Sound,
    links: Links,
    pub blue: bool,
    pub notes: Vec<Note>,
    pub fresh: usize,
    first: bool,
    denied: bool,
    tx: Sender<Order>,
    rx: Receiver<News>,
}

fn worker(h: isize, rx: Receiver<Order>, tx: Sender<News>) {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut page: Option<Page> = None;
    let mut joining: Option<Joining> = None;
    let mut turning: Option<Turning> = None;
    let (mut sound, mut link) = (Sound::default(), Links::default());
    let mut n = 0u32;
    loop {
        let wait = if page.is_some_and(|p| p != Page::Notes) || joining.is_some() || turning.is_some() { 1200 } else { 20_000 };
        let mut all = Vec::new();
        match rx.recv_timeout(Duration::from_millis(wait)) {
            Ok(o) => all.push(o),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        all.extend(rx.try_iter());
        let last = all.iter().rposition(|o| matches!(o, Order::Level(..)));
        for (i, o) in all.into_iter().enumerate() {
            match o {
                Order::Look(p) => {
                    page = p;
                    n = 0;
                }
                Order::Level(..) if Some(i) != last => {}
                Order::Level(Slide::Output, v) => mixer::set(false, v),
                Order::Level(Slide::Input, v) => mixer::set(true, v),
                Order::Level(Slide::Voice(p), v) => mixer::voice(&p, Some(v)),
                Order::Mute(Slide::Voice(p)) => mixer::voice(&p, None),
                Order::Mute(_) | Order::Drop(_) => {}
                Order::Device(id) => mixer::choose(&id),
                Order::Power(blue) => links::power(blue),
                Order::Turn(id, on) => {
                    turning = links::turn(id, on);
                    link.mute = turning.is_none().then_some(id);
                }
                Order::Join(s, key) => {
                    joining = links::join(&s, key.as_deref());
                    link.failed = joining.is_none().then_some(s);
                }
                Order::Leave => links::leave(),
            }
        }
        let post = |m: News| {
            let ok = tx.send(m).is_ok();
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
            ok
        };
        if page == Some(Page::Sound) {
            let s = mixer::read();
            if s != sound {
                sound = s.clone();
                if !post(News::Sound(s)) {
                    return;
                }
            }
        } else {
            if page == Some(Page::Net) && n.is_multiple_of(8) {
                links::scan();
            }
            let l = links::read(&link, page == Some(Page::Net) || joining.is_some(), page == Some(Page::Blue), &mut joining, &mut turning);
            if l != link {
                link = l.clone();
                if !post(News::Links(l)) {
                    return;
                }
            }
        }
        n = n.wrapping_add(1);
    }
}

// [CEN-05]
fn reader(h: isize, rx: Receiver<Option<u32>>, tx: Sender<News>) {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut notes = Notes::default();
    let mut denied = false;
    loop {
        let m = match notes.read() {
            Reading::Notes(v) => {
                denied = false;
                Some(News::Notes(v))
            }
            Reading::Denied if !denied => {
                denied = true;
                Some(News::Denied)
            }
            _ => None,
        };
        if let Some(m) = m {
            if tx.send(m).is_err() {
                return;
            }
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
        }
        match rx.recv_timeout(Duration::from_millis(if denied { 15_000 } else { 1500 })) {
            Ok(id) => notes.drop(id),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

impl Center {
    pub fn new(panel: Panel, bar: HWND) -> Self {
        let h = bar.0 as isize;
        let (out, news) = channel();
        let (tx, orders) = channel::<Order>();
        let (work, jobs) = channel();
        let (drops, ids) = channel();
        let other = out.clone();
        std::thread::spawn(move || worker(h, jobs, out));
        std::thread::spawn(move || reader(h, ids, other));
        std::thread::spawn(move || {
            for o in orders {
                let ok = match o {
                    Order::Drop(id) => drops.send(id).is_ok(),
                    o => work.send(o).is_ok(),
                };
                if !ok {
                    return;
                }
            }
        });
        let _ = tx.send(Order::Look(None));
        Self {
            panel,
            page: None,
            hits: Vec::new(),
            over: None,
            slide: None,
            scroll: 0.0,
            room: 0.0,
            month: 0,
            more: false,
            sound: Sound::default(),
            links: Links::default(),
            blue: false,
            notes: Vec::new(),
            fresh: 0,
            first: true,
            denied: false,
            tx,
            rx: news,
        }
    }

    fn send(&self, o: Order) {
        let _ = self.tx.send(o);
    }

    // [CEN-06]
    pub fn receive(&mut self) -> (bool, Option<Note>) {
        let (mut any, mut new) = (false, None);
        while let Ok(n) = self.rx.try_recv() {
            any = true;
            match n {
                News::Sound(s) => {
                    if self.slide.is_none() {
                        self.sound = s;
                    }
                }
                News::Links(l) => {
                    self.blue = l.blue.is_some();
                    self.links = l;
                }
                News::Denied => self.denied = true,
                News::Notes(v) => {
                    self.denied = false;
                    if !self.first {
                        let fresh: Vec<&Note> = v.iter().filter(|n| !self.notes.iter().any(|o| o.id == n.id)).collect();
                        if self.page != Some(Page::Notes) {
                            self.fresh += fresh.len();
                        }
                        new = fresh.first().map(|n| (*n).clone()).or(new);
                    }
                    self.first = false;
                    self.fresh = self.fresh.min(v.len());
                    self.notes = v;
                }
            }
        }
        (any, new)
    }

    // [CEN-07]
    fn lines(&self, battery: Option<(u8, bool)>) -> Vec<Line> {
        let mut v = Vec::new();
        match self.page {
            Some(Page::Sound) => {
                let s = &self.sound;
                match s.output {
                    Some((at, muted)) => v.push(Line::Level {
                        icon: if muted { icons::VOLUME_OFF } else { icons::VOLUME },
                        name: "Volume".into(),
                        at,
                        muted,
                        what: Slide::Output,
                    }),
                    None => v.push(Line::Text("Aucune sortie audio".into())),
                }
                if let Some((at, muted)) = s.input {
                    v.push(Line::Level { icon: if muted { icons::MIC_OFF } else { icons::MIC }, name: "Micro".into(), at, muted, what: Slide::Input });
                }
                for (t, i, l) in [("Sortie", icons::HEADPHONES, &s.outputs), ("Entrée", icons::MIC, &s.inputs)] {
                    if l.len() > 1 {
                        v.push(Line::Title(t, None));
                        v.extend(l.iter().map(|d| Line::Choice {
                            icon: i,
                            name: d.name.clone(),
                            hint: String::new(),
                            on: d.on,
                            press: Some(Press::Device(d.id.clone())),
                        }));
                    }
                }
                if !s.voices.is_empty() {
                    v.push(Line::Title("Applications", None));
                    v.extend(s.voices.iter().map(|a| Line::Level {
                        icon: if a.muted { icons::VOLUME_OFF } else { icons::VOLUME },
                        name: a.name.clone(),
                        at: a.level,
                        muted: a.muted,
                        what: Slide::Voice(a.program.clone()),
                    }));
                }
                v.push(Line::Title("", Some(("Paramètres du son", Press::Settings("ms-settings:sound")))));
            }
            Some(Page::Net) => {
                let l = &self.links;
                let hint = match (&l.address, l.online) {
                    (a, true) if !a.is_empty() => format!("Connecté  ·  {a}"),
                    (_, true) => "Connecté".into(),
                    (a, false) if !a.is_empty() => "Sans accès à Internet".into(),
                    _ => String::new(),
                };
                let name = if l.name.is_empty() { "Hors connexion".into() } else { l.name.clone() };
                v.push(Line::Text(if hint.is_empty() { name } else { format!("{name}\n{hint}") }));
                if let Some(on) = l.wifi {
                    v.push(Line::Switch { icon: icons::WIFI, name: "Wi-Fi", hint: if on { "Activé" } else { "Coupé" }.into(), on, press: Press::Wifi });
                }
                if l.blocked {
                    v.push(Line::Text("Windows demande l’accès à la position\npour montrer les réseaux Wi-Fi.".into()));
                    v.push(Line::Title("", Some(("Autoriser dans Windows", Press::Settings("ms-settings:privacy-location")))));
                }
                for w in &l.networks {
                    let hint = match () {
                        _ if l.joining.as_ref() == Some(&w.ssid) => "Connexion…".into(),
                        _ if w.on => "Se déconnecter".into(),
                        _ if l.failed.as_ref() == Some(&w.ssid) => "Échec".into(),
                        _ if w.known => format!("Connu  ·  {} %", w.signal),
                        _ => format!("{} %", w.signal),
                    };
                    let press = if w.on { Press::Leave } else { Press::Join(w.ssid.clone(), w.secure && (!w.known || l.failed.as_ref() == Some(&w.ssid))) };
                    v.push(Line::Choice { icon: if w.secure { icons::LOCK } else { icons::WIFI }, name: w.ssid.clone(), hint, on: w.on, press: Some(press) });
                }
                v.push(Line::Title("", Some(("Paramètres réseau", Press::Settings("ms-settings:network")))));
            }
            Some(Page::Blue) => {
                match self.links.blue {
                    Some(on) => v.push(Line::Switch {
                        icon: icons::BLUETOOTH,
                        name: "Bluetooth",
                        hint: if on { "Activé" } else { "Coupé" }.into(),
                        on,
                        press: Press::Blue,
                    }),
                    None => v.push(Line::Text("Ce PC n’a pas de Bluetooth".into())),
                }
                for d in &self.links.paired {
                    let l = &self.links;
                    let hint = match (d.on, d.battery) {
                        _ if d.sound.is_some() && l.turning == d.sound => if d.on { "Déconnexion…" } else { "Connexion…" }.into(),
                        (true, Some(b)) if d.sound.is_some() => format!("{b} %  ·  Déconnecter"),
                        (true, None) if d.sound.is_some() => "Déconnecter".into(),
                        (true, Some(b)) => format!("Connecté  ·  {b} %"),
                        (true, None) => "Connecté".into(),
                        _ if d.sound.is_some() && l.mute == d.sound => "Pas de réponse".into(),
                        _ if d.sound.is_some() => "Connecter".into(),
                        _ => "Associé".into(),
                    };
                    let press = d.sound.filter(|_| l.turning.is_none()).map(|id| Press::Turn(id, !d.on));
                    v.push(Line::Choice {
                        icon: if d.sound.is_some() { icons::HEADPHONES } else { icons::BLUETOOTH },
                        name: d.name.clone(),
                        hint,
                        on: d.on,
                        press,
                    });
                }
                v.push(Line::Title("", Some(("Associer un appareil", Press::Settings("ms-settings:bluetooth")))));
            }
            Some(Page::Notes) => {
                let clear = (!self.notes.is_empty()).then_some(("Tout effacer", Press::Clear));
                v.push(Line::Title("Notifications", clear));
                if self.denied {
                    v.push(Line::Text("Windows n’autorise pas SHADE\nà lire les notifications.".into()));
                    v.push(Line::Title("", Some(("Autoriser dans Windows", Press::Settings("ms-settings:privacy-notifications")))));
                } else if self.notes.is_empty() {
                    v.push(Line::Text("Aucune notification".into()));
                }
                let shown = if self.more { self.notes.len() } else { self.notes.len().min(3) };
                v.extend((0..shown).map(Line::Note));
                match self.notes.len() - shown {
                    0 => {}
                    1 => v.push(Line::Title("", Some(("Voir l’autre notification", Press::More)))),
                    _ => v.push(Line::Title("", Some(("Voir toutes les notifications", Press::More)))),
                }
                v.push(Line::Calendar);
            }
            None => {}
        }
        if let (Some((p, plugged)), true) = (battery, matches!(self.page, Some(Page::Net))) {
            let i = if plugged { icons::CHARGE } else { icons::BATTERY };
            v.insert(
                0,
                Line::Choice { icon: i, name: "Batterie".into(), hint: format!("{p} %{}", if plugged { ", en charge" } else { "" }), on: false, press: None },
            );
        }
        v
    }
}

impl Dock {
    // [CEN-08]
    pub fn show_center(&mut self, p: Option<Page>) {
        let c = &mut self.center;
        let p = if c.page == p { None } else { p };
        (c.page, c.scroll, c.over, c.slide, c.month) = (p, 0.0, None, None, 0);
        c.more = false;
        if p == Some(Page::Notes) {
            c.fresh = 0;
        }
        c.send(Order::Look(p));
        if p.is_some() {
            self.tip.show(false);
        }
        self.paint_center();
        self.paint_bar();
    }

    // [CEN-09]
    pub fn paint_center(&mut self) {
        let Some(page) = self.center.page else { return self.center.panel.show(false) };
        let k = self.k;
        let lines = self.center.lines(self.status.battery);
        let tabs = page != Page::Notes;
        let head = if tabs { 58.0 } else { 12.0 };
        let full: f32 = lines.iter().map(Line::height).sum::<f32>();
        let m = self.monitor.clone();
        let bar = self.bar.at;
        let tall = match self.cfg.cote {
            Side::Bas => bar[1] - m.rect.top,
            Side::Haut => m.rect.bottom - bar[1] - bar[3],
            _ => m.rect.bottom - m.rect.top,
        };
        let most = (tall as f32 / k - 24.0).min(640.0);
        let high = (head + full + 12.0).min(most);
        let (w, h) = ((W * k) as i32, (high * k) as i32);
        let (x, y) = self.beside((w, h), Along::End, (10.0 * k) as i32);
        let at = [x, y, w, h];
        let (ink, accent, r) = (self.ink(), self.accent(), self.radius().min(26.0 * k));
        let q = r * 0.55;
        let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        let names: Vec<(String, String)> = self
            .center
            .notes
            .iter()
            .map(|n| {
                let a = self.launcher.apps.iter().find(|a| a.id.eq_ignore_ascii_case(&n.sender));
                (a.map_or_else(|| guess(&n.sender), |a| a.name.clone()), n.sender.clone())
            })
            .collect();
        let c = &mut self.center;
        c.room = (head + full + 12.0 - high).max(0.0);
        c.scroll = c.scroll.clamp(0.0, c.room);
        c.panel.begin(at, r, &skin);
        let hot = c.over.and_then(|i| c.hits.get(i)).map(|h| h.1.clone());
        c.hits.clear();
        let (f, b) = (&mut c.panel.frame, &mut self.brush);
        let bx = |x: f32, y: f32, w: f32, h: f32| Box2::new(x * k, y * k, w * k, h * k);
        f.fill(bx(0.0, 0.0, W, high), Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 0.16 });
        if tabs {
            let list = [(Page::Sound, icons::VOLUME, "Son"), (Page::Net, icons::NET, "Réseau"), (Page::Blue, icons::BLUETOOTH, "Bluetooth")];
            let each = (W - 24.0) / 3.0;
            for (i, (p, d, t)) in list.into_iter().enumerate() {
                let z = bx(12.0 + i as f32 * each, 12.0, each - 6.0, 36.0);
                let press = Press::Tab(p);
                let a = if p == page {
                    0.16
                } else if hot.as_ref() == Some(&press) {
                    0.1
                } else {
                    0.05
                };
                f.round(b, z, q, ink.alpha(a));
                f.icon(b, d, z.x + 12.0 * k, z.y + 10.0 * k, 16.0 * k, if p == page { accent } else { ink.alpha(0.8) }, false);
                f.text(b, z.x + 36.0 * k, z.y + 23.0 * k, 13.0 * k, t, Align::Left, p == page, ink);
                c.hits.push((z, press));
            }
        }
        f.clip(Some(bx(0.0, head, W, high - head - 6.0)));
        let mut y = head - c.scroll;
        for l in &lines {
            let tall = l.height();
            if y + tall < head - 1.0 || y > high {
                y += tall;
                continue;
            }
            match l {
                Line::Title(t, more) => {
                    f.text(b, 18.0 * k, (y + 23.0) * k, 12.5 * k, t, Align::Left, true, ink.alpha(0.7));
                    if let Some((t, p)) = more {
                        let tw = b.width(t, 12.5 * k, false) / k + 20.0;
                        let z = bx(W - 12.0 - tw, y + 5.0, tw, 26.0);
                        f.round(b, z, q, if hot.as_ref() == Some(p) { accent.alpha(0.3) } else { ink.alpha(0.07) });
                        f.text(b, z.x + z.w / 2.0, z.y + 17.5 * k, 12.5 * k, t, Align::Center, false, ink);
                        c.hits.push((z, p.clone()));
                    }
                }
                Line::Text(t) => {
                    for (i, t) in t.split('\n').enumerate() {
                        let t = b.elide(t, 13.0 * k, false, (W - 36.0) * k);
                        f.text(b, 18.0 * k, (y + 18.0 + i as f32 * 17.0) * k, 13.0 * k, &t, Align::Left, i == 0, ink.alpha(if i == 0 { 0.92 } else { 0.65 }));
                    }
                }
                Line::Level { icon, name, at, muted, what } => {
                    let (press, slide) = (Press::Mute(what.clone()), Press::Slide(what.clone()));
                    let z = bx(12.0, y + 10.0, 32.0, 32.0);
                    f.round(b, z, q, ink.alpha(if hot.as_ref() == Some(&press) { 0.14 } else { 0.05 }));
                    f.icon(b, icon, z.x + 8.0 * k, z.y + 8.0 * k, 16.0 * k, if *muted { ink.alpha(0.45) } else { ink }, false);
                    c.hits.push((z, press));
                    let t = b.elide(name, 12.5 * k, false, (W - 130.0) * k);
                    f.text(b, 56.0 * k, (y + 20.0) * k, 12.5 * k, &t, Align::Left, false, ink.alpha(0.85));
                    f.text(
                        b,
                        (W - 18.0) * k,
                        (y + 20.0) * k,
                        12.5 * k,
                        &format!("{:.0} %", at * 100.0),
                        Align::Right,
                        true,
                        ink.alpha(if *muted { 0.4 } else { 0.9 }),
                    );
                    let track = bx(56.0, y + 32.0, W - 74.0, 5.0);
                    f.round(b, track, 2.5 * k, ink.alpha(0.16));
                    let on = if *muted { ink.alpha(0.35) } else { accent };
                    let x = track.w * at.clamp(0.0, 1.0);
                    f.round(b, Box2::new(track.x, track.y, x.max(5.0 * k), track.h), 2.5 * k, on);
                    let s = if hot.as_ref() == Some(&slide) { 15.0 } else { 12.0 } * k;
                    f.round(b, Box2::new(track.x + x - s / 2.0, track.y + track.h / 2.0 - s / 2.0, s, s), s / 2.0, ink);
                    c.hits.push((bx(50.0, y + 24.0, W - 62.0, 22.0), slide));
                }
                Line::Choice { icon, name, hint, on, press } => {
                    let z = bx(12.0, y + 1.0, W - 24.0, 34.0);
                    if *on {
                        f.round(b, z, q, accent.alpha(0.24));
                    } else if press.is_some() && hot == *press {
                        f.round(b, z, q, ink.alpha(0.09));
                    }
                    f.icon(b, icon, z.x + 10.0 * k, z.y + 9.0 * k, 16.0 * k, ink.alpha(0.8), false);
                    let hw = b.width(hint, 12.0 * k, false);
                    let t = b.elide(name, 13.0 * k, false, z.w - 60.0 * k - hw);
                    f.text(b, z.x + 36.0 * k, z.y + 21.5 * k, 13.0 * k, &t, Align::Left, false, ink);
                    f.text(b, z.x + z.w - 12.0 * k, z.y + 21.5 * k, 12.0 * k, hint, Align::Right, false, ink.alpha(0.6));
                    if let Some(p) = press {
                        c.hits.push((z, p.clone()));
                    }
                }
                Line::Switch { icon, name, hint, on, press } => {
                    let z = bx(12.0, y + 2.0, W - 24.0, 46.0);
                    f.round(b, z, q, ink.alpha(if hot.as_ref() == Some(press) { 0.12 } else { 0.06 }));
                    f.icon(b, icon, z.x + 12.0 * k, z.y + 14.0 * k, 18.0 * k, if *on { accent } else { ink.alpha(0.6) }, false);
                    f.text(b, z.x + 42.0 * k, z.y + 20.0 * k, 13.5 * k, name, Align::Left, true, ink);
                    f.text(b, z.x + 42.0 * k, z.y + 36.0 * k, 12.0 * k, hint, Align::Left, false, ink.alpha(0.6));
                    let t = Box2::new(z.x + z.w - 54.0 * k, z.y + 12.0 * k, 40.0 * k, 22.0 * k);
                    f.round(b, t, 11.0 * k, if *on { accent } else { ink.alpha(0.22) });
                    let x = if *on { t.x + 21.0 * k } else { t.x + 3.0 * k };
                    f.round(b, Box2::new(x, t.y + 3.0 * k, 16.0 * k, 16.0 * k), 8.0 * k, Color::WHITE);
                    c.hits.push((z, press.clone()));
                }
                Line::Note(i) => {
                    let n = &c.notes[*i];
                    let (z, press) = (bx(12.0, y + 3.0, W - 24.0, 86.0), Press::Note(*i));
                    let on = hot.as_ref() == Some(&press) || hot.as_ref() == Some(&Press::Drop(n.id));
                    f.round(b, z, q, ink.alpha(if on { 0.12 } else { 0.06 }));
                    let px = (18.0 * k) as u32;
                    let (name, id) = &names[*i];
                    match self.icons.get(id, px, || path_of(id)) {
                        Some(p) => f.image(p, z.x + 12.0 * k, z.y + 9.0 * k),
                        None => f.icon(b, icons::BELL, z.x + 13.0 * k, z.y + 10.0 * k, 15.0 * k, accent, false),
                    }
                    let when = ago(n.at, assist::now());
                    let ww = b.width(&when, 11.5 * k, false);
                    let t = b.elide(name, 12.0 * k, false, z.w - 90.0 * k - ww);
                    f.text(b, z.x + 38.0 * k, z.y + 22.0 * k, 12.0 * k, &t, Align::Left, false, ink.alpha(0.65));
                    if on {
                        let x = Box2::new(z.x + z.w - 30.0 * k, z.y + 6.0 * k, 24.0 * k, 24.0 * k);
                        f.round(b, x, q.min(12.0 * k), ink.alpha(if hot.as_ref() == Some(&Press::Drop(n.id)) { 0.2 } else { 0.08 }));
                        f.icon(b, icons::CLOSE, x.x + 6.0 * k, x.y + 6.0 * k, 12.0 * k, ink, false);
                    } else {
                        f.text(b, z.x + z.w - 12.0 * k, z.y + 22.0 * k, 11.5 * k, &when, Align::Right, false, ink.alpha(0.5));
                    }
                    let t = b.elide(&n.title, 13.0 * k, true, z.w - 26.0 * k);
                    f.text(b, z.x + 13.0 * k, z.y + 42.0 * k, 13.0 * k, &t, Align::Left, true, ink);
                    let (one, two) = b.wrap(&n.body, 12.5 * k, z.w - 26.0 * k);
                    f.text(b, z.x + 13.0 * k, z.y + 59.0 * k, 12.5 * k, &one, Align::Left, false, ink.alpha(0.8));
                    f.text(b, z.x + 13.0 * k, z.y + 75.0 * k, 12.5 * k, &two, Align::Left, false, ink.alpha(0.8));
                    c.hits.push((z, press));
                    c.hits.push((Box2::new(z.x + z.w - 30.0 * k, z.y + 6.0 * k, 24.0 * k, 24.0 * k), Press::Drop(n.id)));
                }
                Line::Calendar => {
                    const MONTHS: [&str; 12] =
                        ["Janvier", "Février", "Mars", "Avril", "Mai", "Juin", "Juillet", "Août", "Septembre", "Octobre", "Novembre", "Décembre"];
                    let t = unsafe { GetLocalTime() };
                    let (yy, mm) = turn(t.wYear as i32, (t.wMonth as u32).clamp(1, 12), c.month);
                    f.fill(bx(18.0, y + 6.0, W - 36.0, 1.0), ink.alpha(0.12));
                    f.text(b, 18.0 * k, (y + 32.0) * k, 13.5 * k, &format!("{} {yy}", MONTHS[mm as usize - 1]), Align::Left, true, ink);
                    for (i, (d, by)) in [(icons::LEFT, -1), (icons::RIGHT, 1)].into_iter().enumerate() {
                        let z = bx(W - 74.0 + i as f32 * 30.0, y + 14.0, 26.0, 26.0);
                        if hot.as_ref() == Some(&Press::Month(by)) {
                            f.round(b, z, q.min(13.0 * k), ink.alpha(0.12));
                        }
                        f.icon(b, d, z.x + 6.0 * k, z.y + 6.0 * k, 14.0 * k, ink.alpha(0.8), false);
                        c.hits.push((z, Press::Month(by)));
                    }
                    let (first, days) = month(yy, mm);
                    let cell = (W - 36.0) / 7.0;
                    for (i, d) in ["lu", "ma", "me", "je", "ve", "sa", "di"].into_iter().enumerate() {
                        f.text(b, (18.0 + (i as f32 + 0.5) * cell) * k, (y + 60.0) * k, 11.5 * k, d, Align::Center, false, ink.alpha(0.5));
                    }
                    for d in 1..=days {
                        let n = first + d - 1;
                        let (x, top) = (18.0 + ((n % 7) as f32 + 0.5) * cell, y + 68.0 + (n / 7) as f32 * 25.0);
                        let now = c.month == 0 && d == t.wDay as u32;
                        if now {
                            f.round(b, bx(x - 12.0, top, 24.0, 24.0), 12.0 * k, accent);
                        }
                        let col =
                            if now { if accent.luminance() > 0.6 { Color::INK } else { Color::WHITE } } else { ink.alpha(if n % 7 > 4 { 0.6 } else { 0.92 }) };
                        f.text(b, x * k, (top + 16.5) * k, 12.5 * k, &d.to_string(), Align::Center, now, col);
                    }
                }
            }
            y += tall;
        }
        f.clip(None);
        if c.room > 0.0 {
            let (all, body) = (head + full + 12.0, high - head - 12.0);
            let len = (body * high / all).max(24.0);
            f.round(b, bx(W - 7.0, head + (body - len) * c.scroll / c.room, 3.0, len), 1.5 * k, ink.alpha(0.3));
        }
        for h in &mut c.hits {
            if !matches!(h.1, Press::Tab(_)) {
                h.0 = h.0.meet(Box2::new(0.0, head * k, W * k, (high - head) * k));
            }
        }
        c.panel.present();
        c.panel.show(true);
    }

    // [CEN-10]
    pub fn center_move(&mut self, x: f32, y: f32) {
        if self.center.slide.is_some() {
            return self.center_slide(x);
        }
        let o = self.center.hits.iter().rposition(|h| h.0.has(x, y));
        if o != self.center.over {
            self.center.over = o;
            self.paint_center();
        }
    }

    pub fn center_down(&mut self, x: f32, y: f32) {
        if let Some((_, Press::Slide(s))) = self.center.hits.iter().rev().find(|h| h.0.has(x, y)) {
            let k = self.k;
            self.center.slide = Some((s.clone(), Box2::new(56.0 * k, 0.0, (W - 74.0) * k, 0.0)));
            self.center_slide(x);
        }
    }

    // [CEN-11]
    fn center_slide(&mut self, x: f32) {
        let c = &mut self.center;
        let Some((s, t)) = c.slide.clone() else { return };
        let v = ((x - t.x) / t.w).clamp(0.0, 1.0);
        match &s {
            Slide::Output => c.sound.output = Some((v, false)),
            Slide::Input => c.sound.input = Some((v, false)),
            Slide::Voice(p) => c.sound.voices.iter_mut().filter(|a| a.program == *p).for_each(|a| (a.level, a.muted) = (v, false)),
        }
        c.send(Order::Level(s, v));
        self.paint_center();
    }

    // [CEN-12]
    pub fn center_up(&mut self, x: f32, y: f32) -> Then {
        if self.center.slide.take().is_some() {
            return Then::Nothing;
        }
        let Some(p) = self.center.hits.iter().rev().find(|h| h.0.has(x, y)).map(|h| h.1.clone()) else { return Then::Nothing };
        let c = &mut self.center;
        match p {
            Press::Tab(p) if c.page != Some(p) => self.show_center(Some(p)),
            Press::Tab(_) | Press::Slide(_) => {}
            Press::Mute(Slide::Output) => {
                use shade_win::audio::{Source, Volume};
                Volume::toggle(Source::Output);
                c.sound.output = Volume::read(Source::Output);
                self.volume();
            }
            Press::Mute(Slide::Input) => {
                use shade_win::audio::{Source, Volume};
                Volume::toggle(Source::Input);
                c.sound.input = Volume::read(Source::Input);
            }
            Press::Mute(s) => c.send(Order::Mute(s)),
            Press::Device(id) => c.send(Order::Device(id)),
            Press::Wifi => c.send(Order::Power(false)),
            Press::Blue => c.send(Order::Power(true)),
            Press::Turn(id, on) => {
                c.links.turning = Some(id);
                c.send(Order::Turn(id, on));
            }
            Press::Join(s, true) => return Then::Key(s),
            Press::Join(s, false) => self.join(s, None),
            Press::Leave => c.send(Order::Leave),
            Press::Settings(u) => {
                self.show_center(None);
                return Then::Launch(u.into());
            }
            Press::Note(i) => {
                let Some(n) = c.notes.get(i).cloned() else { return Then::Nothing };
                self.show_center(None);
                return Then::Launch(n.link.unwrap_or_else(|| path_of(&n.sender)));
            }
            Press::Drop(id) => {
                c.notes.retain(|n| n.id != id);
                c.send(Order::Drop(Some(id)));
            }
            Press::Clear => {
                c.notes.clear();
                c.send(Order::Drop(None));
            }
            Press::Month(by) => c.month += by,
            Press::More => c.more = true,
        }
        self.paint_center();
        Then::Nothing
    }

    pub fn join(&mut self, s: String, key: Option<String>) {
        self.center.links.joining = Some(s.clone());
        self.center.send(Order::Join(s, key));
        self.paint_center();
    }

    pub fn center_wheel(&mut self, n: f32) {
        self.center.scroll -= n * 60.0;
        self.paint_center();
    }
}

// [CEN-13]
fn guess(sender: &str) -> String {
    let s = sender.split('!').next().unwrap_or_default();
    let s = s.split('_').next().unwrap_or_default();
    s.rsplit(['\\', '.']).find(|p| p.len() > 2 && !p.eq_ignore_ascii_case("exe")).unwrap_or(s).to_string()
}

#[cfg(test)]
mod tests {
    use super::guess;

    #[test]
    fn nom_lisible() {
        assert_eq!(guess("Microsoft.WindowsStore_8wekyb3d8bbwe!App"), "WindowsStore");
        assert_eq!(guess("com.squirrel.Discord.Discord"), "Discord");
        assert_eq!(guess("{1AC14E77}\\Outil\\outil.exe"), "outil");
    }
}
