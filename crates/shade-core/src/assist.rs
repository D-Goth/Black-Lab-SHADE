use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

pub const RELAY: &str = "--releve-ia";
const DAY: u64 = 86_400;
const EVENTS: [(&str, Option<&str>); 10] = [
    ("SessionStart", None),
    ("UserPromptSubmit", None),
    ("PreToolUse", None),
    ("PostToolUse", None),
    ("PostToolUseFailure", None),
    ("PermissionRequest", None),
    ("Notification", Some("permission_prompt|elicitation_dialog|agent_needs_input")),
    ("Stop", None),
    ("StopFailure", None),
    ("SessionEnd", None),
];

// [IAA-01]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Gauge {
    pub pct: f32,
    pub fin: u64,
}

// [IAA-02]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Libre,
    Fini,
    Travaille,
    Erreur,
    Attend,
}

// [IAA-12]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gesture {
    Lire,
    Chercher,
    Ecrire,
    Noter,
    Commande,
    Web,
    Agents,
    Outil,
}

pub fn gesture(tool: &str) -> Gesture {
    match tool {
        "Read" | "NotebookRead" | "ReadMcpResourceTool" => Gesture::Lire,
        "Grep" | "Glob" | "LS" | "ToolSearch" | "LSP" => Gesture::Chercher,
        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => Gesture::Ecrire,
        "Bash" | "PowerShell" | "BashOutput" | "Monitor" => Gesture::Commande,
        "WebFetch" | "WebSearch" => Gesture::Web,
        "Task" | "Agent" | "SendMessage" => Gesture::Agents,
        t if t.starts_with("Todo") || t.starts_with("Task") || t.contains("PlanMode") => Gesture::Noter,
        _ => Gesture::Outil,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub nom: String,
    pub etat: State,
    pub vu: u64,
    #[serde(default)]
    pub geste: Option<Gesture>,
    #[serde(default)]
    pub apres: bool,
}

// [IAA-03]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Usage {
    pub cinq_heures: Option<Gauge>,
    pub sept_jours: Option<Gauge>,
    pub releve: u64,
    pub courbe: Vec<(u64, f32)>,
    pub sessions: BTreeMap<String, Session>,
}

impl Usage {
    // [IAA-04]
    pub fn absorb(&mut self, v: &Value, now: u64) -> bool {
        let before = self.clone();
        let id: String = v["session_id"].as_str().unwrap_or_default().chars().take(80).collect();
        match v["hook_event_name"].as_str() {
            Some(e) => self.event(e, &id, v, now),
            None => {
                let l = &v["rate_limits"];
                let (a, b) = (gauge(&l["five_hour"], now), gauge(&l["seven_day"], now));
                let old = now.saturating_sub(self.releve) > 600;
                let fresh = merge(&mut self.cinq_heures, a, old, now) | merge(&mut self.sept_jours, b, old, now);
                if fresh {
                    self.releve = now;
                    if let Some(g) = self.cinq_heures {
                        if self.courbe.last().is_none_or(|p| now.saturating_sub(p.0) >= 300 || g.pct < p.1) {
                            self.courbe.push((now, g.pct));
                        } else if let Some(p) = self.courbe.last_mut() {
                            p.1 = g.pct;
                        }
                    }
                }
            }
        }
        self.courbe.retain(|p| now.saturating_sub(p.0) < DAY);
        self.sessions.retain(|_, s| now.saturating_sub(s.vu) < DAY / 2);
        while self.sessions.len() > 40 {
            let Some(k) = self.sessions.iter().min_by_key(|s| s.1.vu).map(|s| s.0.clone()) else { break };
            self.sessions.remove(&k);
        }
        *self != before
    }

    // [IAA-05]
    fn event(&mut self, e: &str, id: &str, v: &Value, now: u64) {
        if id.is_empty() {
            return;
        }
        let nested = v["agent_id"].is_string();
        let etat = match e {
            "SessionEnd" => {
                self.sessions.remove(id);
                return;
            }
            "SessionStart" => State::Libre,
            "UserPromptSubmit" | "PreToolUse" | "PostToolUse" | "PostToolUseFailure" => State::Travaille,
            "PermissionRequest" | "Notification" => State::Attend,
            "Stop" if !nested => State::Fini,
            "StopFailure" if !nested => State::Erreur,
            _ => return,
        };
        let geste = v["tool_name"].as_str().filter(|t| etat == State::Travaille && !t.is_empty()).map(gesture);
        let cwd = v["cwd"].as_str().unwrap_or_default().trim_end_matches(['/', '\\']);
        let nom = cwd.rsplit(['/', '\\']).next().unwrap_or_default().chars().filter(|c| !c.is_control()).take(40).collect();
        self.sessions.insert(id.into(), Session { nom, etat, vu: now, geste, apres: e != "PreToolUse" });
    }

    // [IAA-06]
    pub fn top(&self, now: u64) -> Option<&Session> {
        let live = |s: &&Session| {
            let age = now.saturating_sub(s.vu);
            match s.etat {
                State::Libre => false,
                State::Fini | State::Erreur => age < 600,
                State::Travaille => age < 3 * 3600,
                State::Attend => true,
            }
        };
        self.sessions.values().filter(live).max_by_key(|s| (s.etat, s.vu))
    }

    pub fn state(&self, now: u64) -> Option<(State, &str)> {
        self.top(now).map(|s| (s.etat, s.nom.as_str()))
    }

    pub fn phrase(&self, now: u64) -> Option<String> {
        let (s, nom) = self.state(now)?;
        let on = if nom.is_empty() { String::new() } else { format!(" ({nom})") };
        Some(match s {
            State::Attend => format!("Claude attend votre réponse{on}"),
            State::Travaille => format!("Claude travaille{on}"),
            State::Erreur => format!("Claude s’est arrêté sur une erreur{on}"),
            _ => format!("Claude a terminé{on}"),
        })
    }
}

impl Gauge {
    pub fn live(self, now: u64) -> Option<f32> {
        (self.fin > now).then_some(self.pct)
    }
}

fn gauge(v: &Value, now: u64) -> Option<Gauge> {
    let pct = v["used_percentage"].as_f64().filter(|p| p.is_finite())?.clamp(0.0, 100.0) as f32;
    let fin = v["resets_at"].as_f64().filter(|t| *t > 0.0)? as u64;
    (fin > now && fin < now + 30 * DAY).then_some(Gauge { pct, fin })
}

// [IAA-07]
fn merge(slot: &mut Option<Gauge>, new: Option<Gauge>, old: bool, now: u64) -> bool {
    let Some(n) = new else { return false };
    let keep = slot.is_some_and(|s| s.fin > now && (n.fin + 60 < s.fin || (n.fin.abs_diff(s.fin) <= 60 && n.pct < s.pct && !old)));
    if !keep {
        *slot = Some(n);
    }
    !keep
}

// [IAA-08]
pub fn span(s: u64) -> String {
    let m = s.div_ceil(60);
    match m {
        0..60 => format!("{m} min"),
        60..1440 => format!("{} h {:02}", m / 60, m % 60),
        _ => format!("{} j {} h", m / 1440, m % 1440 / 60),
    }
}

pub fn ago(at: u64, now: u64) -> String {
    let s = now.saturating_sub(at);
    if s < 90 { "à l’instant".into() } else { format!("il y a {}", span(s)) }
}

fn ours(v: &Value) -> bool {
    v["args"].as_array().is_some_and(|a| a.iter().any(|x| x == RELAY)) || v["command"].as_str().is_some_and(|c| c.contains(RELAY))
}

// [IAA-09]
pub fn linked(v: &Value) -> bool {
    let hook = |g: &Value| g["hooks"].as_array().is_some_and(|h| h.iter().any(ours));
    ours(&v["statusLine"]) || v["hooks"].as_object().is_some_and(|h| h.values().any(|l| l.as_array().is_some_and(|l| l.iter().any(hook))))
}

// [IAA-13]
pub fn complete(v: &Value) -> bool {
    let hook = |g: &Value| g["hooks"].as_array().is_some_and(|h| h.iter().any(ours));
    EVENTS.iter().all(|(e, _)| v["hooks"][e].as_array().is_some_and(|l| l.iter().any(hook)))
}

// [IAA-10]
pub fn unlink(v: &mut Value) {
    let Some(root) = v.as_object_mut() else { return };
    if root.get("statusLine").is_some_and(ours) {
        root.shift_remove("statusLine");
    }
    let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    hooks.retain(|_, l| {
        let Some(groups) = l.as_array_mut() else { return true };
        let all = groups.len();
        groups.retain_mut(|g| {
            let Some(h) = g["hooks"].as_array_mut() else { return true };
            let n = h.len();
            h.retain(|x| !ours(x));
            h.len() == n || !h.is_empty()
        });
        groups.len() == all || !groups.is_empty()
    });
    if hooks.is_empty() {
        root.shift_remove("hooks");
    }
}

// [IAA-11]
pub fn link(v: &mut Value, exe: &str, line: &str) -> Option<bool> {
    unlink(v);
    let root = v.as_object_mut()?;
    let hooks = root.entry("hooks").or_insert_with(|| Value::Object(Map::new())).as_object_mut()?;
    if EVENTS.iter().any(|(e, _)| hooks.get(*e).is_some_and(|l| !l.is_array())) {
        return None;
    }
    for (e, matcher) in EVENTS {
        let mut g = json!({ "hooks": [{ "type": "command", "command": exe, "args": [RELAY], "timeout": 5 }] });
        if let Some(m) = matcher {
            g["matcher"] = m.into();
        }
        if let Some(l) = hooks.entry(e).or_insert_with(|| json!([])).as_array_mut() {
            l.push(g);
        }
    }
    let free = !root.contains_key("statusLine");
    if free {
        root.insert("statusLine".into(), json!({ "type": "command", "command": line }));
    }
    Some(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: u64 = 1_800_000_000;

    fn line(p5: f64, end: u64, p7: f64) -> Value {
        json!({"session_id":"a","rate_limits":{"five_hour":{"used_percentage":p5,"resets_at":end},"seven_day":{"used_percentage":p7,"resets_at":T + 3 * DAY}}})
    }

    #[test]
    fn jauges_et_remise_a_zero() {
        let mut u = Usage::default();
        assert!(u.absorb(&line(23.5, T + 7200, 41.0), T));
        assert_eq!(u.cinq_heures.unwrap().live(T), Some(23.5));
        assert_eq!(u.cinq_heures.unwrap().live(T + 7200), None);
        assert!(!u.absorb(&line(12.0, T + 7200, 41.0), T), "une session en retard ne fait pas reculer la jauge");
        assert!(u.absorb(&line(3.0, T + 20_000, 42.0), T + 8000));
        assert_eq!(u.courbe.len(), 2);
        assert!(!u.absorb(&json!({"session_id":"a"}), T + 8001));
        assert!(!u.absorb(&json!([1, "x"]), T + 8001));
        assert!(!Usage::default().absorb(&line(20.0, T - 5, 0.0), T + 9 * DAY));
    }

    #[test]
    fn suivi_des_sessions() {
        let mut u = Usage::default();
        let go = |id: &str, e: &str, t: u64, u: &mut Usage| u.absorb(&json!({"session_id":id,"hook_event_name":e,"cwd":"C:\\dev\\shade\\"}), t);
        go("a", "UserPromptSubmit", T, &mut u);
        assert_eq!(u.phrase(T).unwrap(), "Claude travaille (shade)");
        go("b", "UserPromptSubmit", T + 1, &mut u);
        go("a", "PermissionRequest", T + 2, &mut u);
        assert_eq!(u.state(T + 2).unwrap().0, State::Attend);
        go("a", "PostToolUse", T + 3, &mut u);
        go("a", "Stop", T + 4, &mut u);
        assert_eq!(u.state(T + 4).unwrap().0, State::Travaille);
        u.absorb(&json!({"session_id":"b","hook_event_name":"Stop","agent_id":"x"}), T + 5);
        assert_eq!(u.state(T + 5).unwrap().0, State::Travaille);
        go("b", "SessionEnd", T + 6, &mut u);
        assert_eq!(u.state(T + 6).unwrap().0, State::Fini);
        assert_eq!(u.state(T + 900), None);
    }

    #[test]
    fn reglages_de_claude_code_preserves() {
        let own = json!({"model":"opus","hooks":{"Stop":[{"hooks":[{"type":"command","command":"son.exe"}]}],"PreToolUse":[]},"env":{"A":"1"}});
        let mut v = own.clone();
        assert_eq!(link(&mut v, "C:\\s.exe", "C:/s.exe --releve-ia"), Some(true));
        assert!(linked(&v) && v["hooks"]["Stop"].as_array().unwrap().len() == 2);
        assert!(complete(&v));
        let mut part = v.clone();
        part["hooks"]["PreToolUse"] = json!([]);
        assert!(linked(&part) && !complete(&part));
        let once = v.clone();
        link(&mut v, "C:\\s.exe", "C:/s.exe --releve-ia");
        assert_eq!(v, once);
        unlink(&mut v);
        assert_eq!(v["hooks"]["Stop"], own["hooks"]["Stop"]);
        assert_eq!((&v["model"], &v["env"]), (&own["model"], &own["env"]));
        assert!(!linked(&v));
        let mut w = json!({"statusLine":{"type":"command","command":"moi"}});
        assert_eq!(link(&mut w, "x", "x --releve-ia"), Some(false));
        unlink(&mut w);
        assert_eq!(w, json!({"statusLine":{"type":"command","command":"moi"}}));
        assert_eq!(link(&mut json!([]), "x", "y"), None);
        assert_eq!(link(&mut json!({"hooks":{"Stop":3}}), "x", "y"), None);
    }

    #[test]
    fn durees() {
        assert_eq!([span(59), span(7800), span(3 * DAY + 7200)], ["1 min", "2 h 10", "3 j 2 h"]);
        assert_eq!(ago(T, T + 30), "à l’instant");
    }
}
