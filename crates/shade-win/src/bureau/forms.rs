use shade_core::config::{Config, Kind};
use shade_core::watch;
use shade_win::prompt::{self, Answer, Field, Form};
use shade_win::{look, sys};

use super::sensors;

// [FRM-01]
fn reveal(c: &mut Config, k: Kind) {
    c.modules.iter_mut().filter(|p| p.module == k).for_each(|p| p.visible = true);
}

fn lines(t: &str) -> Vec<String> {
    t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

// [FRM-02]
pub fn city() {
    let help = "Nom de votre ville. Seul ce nom est envoyé à Open-Meteo.\nLaissez vide pour désactiver la météo.";
    if let Some(t) = prompt::ask("Météo", help, &look::config().meteo.ville, false) {
        look::change(|c| {
            c.meteo.ville = t.trim().chars().take(80).collect();
            reveal(c, Kind::Weather);
        });
    }
}

// [FRM-03]
pub fn rss() {
    let help = "Une adresse de flux par ligne (RSS ou Atom).\nLaissez vide pour désactiver le module.";
    if let Some(t) = prompt::ask("Flux RSS", help, &look::config().rss.flux.join("\n"), true) {
        look::change(|c| {
            c.rss.flux = lines(&t);
            reveal(c, Kind::Rss);
        });
    }
}

// [FRM-04]
pub fn stocks() {
    let help = "Un code par ligne, au format Yahoo Finance.\nExemples : ^FCHI (CAC 40), AIR.PA (Airbus), BTC-EUR.";
    if let Some(t) = prompt::ask("Bourse", help, &look::config().bourse.valeurs.join("\n"), true) {
        look::change(|c| {
            c.bourse.valeurs = lines(&t.to_uppercase());
            reveal(c, Kind::Stocks);
        });
    }
}

// [FRM-05]
pub fn sites() {
    let help = "Un site ou un service par ligne : nom = adresse.\n\
        Une adresse web (https://exemple.fr) ou une machine et son port (192.168.1.10:445).\n\
        Laissez vide pour ne rien surveiller.";
    let Some(t) = prompt::ask("Services web", help, &watch::to_text(&look::config().sites.cibles), true) else { return };
    let (v, bad) = watch::from_text(&t);
    look::change(|c| {
        c.sites.cibles = v;
        reveal(c, Kind::Sites);
    });
    if !bad.is_empty() {
        sys::alert(&format!("Ces lignes n’ont pas été comprises et ne sont pas gardées :\n{}", bad.join("\n")));
    }
}

// [FRM-06]
pub fn disks() {
    let hidden = look::config().disques_masques;
    let all = sensors::letters();
    let fields = all.iter().map(|d| Field::check(d, !hidden.contains(d))).collect();
    let help = "Les disques sont trouvés tout seuls : disques internes, clés USB et lecteurs réseau.\nDécochez ceux que vous ne voulez pas voir.";
    let form = Form { title: "Disques affichés", help, icon: shade_core::icons::DRIVE, fields, yes: "Enregistrer", no: Some("Annuler"), careful: false };
    if let Answer::Yes(v) = prompt::form(form) {
        look::change(|c| {
            c.disques_masques.retain(|d| !all.contains(d));
            c.disques_masques.extend(all.iter().zip(&v).filter(|(_, f)| !f.on()).map(|(d, _)| d.clone()));
        });
    }
}
