//! Les gestes au clavier, les commandes qu'envoient noter, relier, délier et regrouper, et
//! l'argument d'une commande.

use commandes::{Captation, Noter, Regrouper, Relier};
use leptos::web_sys::{HtmlInputElement, HtmlTextAreaElement};
use serde::Serialize;
use wasm_bindgen::JsCast;

/// `Ctrl+Z` annule un geste de tri hors d'un champ de texte seulement ; `Ctrl+Maj+Z`, qui donne
/// « Z », aussi.
pub(super) fn ctrl_z_annule(touche: &str, ctrl: bool, dans_un_champ: bool) -> bool {
    ctrl && !dans_un_champ && touche.eq_ignore_ascii_case("z")
}

/// Noter en un geste (CAP-01 · 4) : `Entrée` dans le champ, un texte non vide une fois ses blancs
/// ôtés. La note part sans ses blancs autour, avec le décalage local du geste ; aucun titre n'est
/// demandé.
pub(super) fn note_a_envoyer(champ: &str, touche: &str, decalage_minutes: i32) -> Option<Noter> {
    let texte = champ.trim();
    (touche == "Enter" && !texte.is_empty()).then(|| Noter {
        texte: texte.to_string(),
        decalage_minutes,
    })
}

/// La commande `Relier` des idées `a` et `b`, chacune avec l'instant de sa naissance, en
/// secondes : chacune datée, dans le message du journal, au décalage local de cet instant, que
/// rend `decalage` (`natif::decalage_a`), jamais à celui du geste. Relier et délier la partagent.
fn commande_de_lien(a: (String, i64), b: (String, i64), decalage: impl Fn(i64) -> i32) -> Relier {
    let (decalage_minutes, decalage_b_minutes) = (decalage(a.1), decalage(b.1));
    Relier {
        a: a.0,
        b: b.0,
        decalage_minutes,
        decalage_b_minutes,
    }
}

/// La commande `Relier` des idées cochées, si elles sont deux, chacune avec sa naissance
/// (`commande_de_lien`) ; une seule, ou trois, aucune.
pub(super) fn relier_les_cochees(
    cochees: &[(String, i64)],
    decalage: impl Fn(i64) -> i32,
) -> Option<Relier> {
    match cochees {
        [a, b] => Some(commande_de_lien(a.clone(), b.clone(), decalage)),
        _ => None,
    }
}

/// La commande qui délie l'idée du volet `idee` de l'autre bout `autre` de l'un de ses liens,
/// chacun avec la naissance que le volet en a lue : `commande_de_lien`, par `decalage`. Un bout
/// dont la naissance ne s'est pas lue (`None`) n'a pas d'instant où lire son décalage : il prend
/// `du_geste`, le décalage du geste, et son jour, dans le message, peut s'écarter d'un de celui de
/// sa naissance. C'est la limite d'un bout illisible.
pub(super) fn deliaison(
    idee: (String, Option<i64>),
    autre: (String, Option<i64>),
    decalage: impl Fn(i64) -> i32,
    du_geste: i32,
) -> Relier {
    let ((a, le_a), (b, le_b)) = (idee, autre);
    let mut commande = commande_de_lien(
        (a, le_a.unwrap_or_default()),
        (b, le_b.unwrap_or_default()),
        decalage,
    );
    if le_a.is_none() {
        commande.decalage_minutes = du_geste;
    }
    if le_b.is_none() {
        commande.decalage_b_minutes = du_geste;
    }
    commande
}

/// Les captations choisies `choisies` que la cible ne porte pas encore, parmi
/// `captations_de_la_cible`, dans l'ordre du choix : chacune se regroupe dans la cible, et
/// « Regrouper ici (N) » les compte ; une captation que la cible porte déjà, non.
pub(super) fn a_regrouper_dans<'a>(
    choisies: &'a [(Captation, i64)],
    captations_de_la_cible: &'a [Captation],
) -> impl Iterator<Item = &'a (Captation, i64)> {
    choisies
        .iter()
        .filter(move |(captation, _)| !captations_de_la_cible.contains(captation))
}

/// Les commandes d'un regroupement (question 3) : une par captation choisie, dans l'ordre du choix,
/// vers `cible`, née à `le_de_la_cible` ; une captation que la cible porte déjà n'en donne aucune
/// (`a_regrouper_dans`) ; chaque décalage lu par `decalage_a` à l'instant qu'il date : la cible à
/// sa naissance, la source à celle de l'idée que la captation quitte, notée quand elle a été
/// choisie, jamais au décalage du geste.
pub(super) fn commandes_de_regroupement(
    choisies: &[(Captation, i64)],
    cible: &str,
    le_de_la_cible: i64,
    captations_de_la_cible: &[Captation],
    decalage_a: impl Fn(i64) -> i32,
) -> Vec<Regrouper> {
    a_regrouper_dans(choisies, captations_de_la_cible)
        .map(|(captation, le_de_la_source)| Regrouper {
            captation: captation.clone(),
            cible: cible.to_string(),
            decalage_minutes: decalage_a(le_de_la_cible),
            decalage_source_minutes: decalage_a(*le_de_la_source),
        })
        .collect()
}

/// L'issue d'un regroupement : chaque `Regrouper` fait, sans refus ; ou un refus, qui l'a arrêté
/// après les captations déjà regroupées `faites`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum IssueDuRegroupement {
    SansRefus,
    Refuse { faites: Vec<Captation> },
}

/// Ce que deviennent les choix `choisies` après un regroupement d'issue `issue` : sans refus, ils
/// se vident tous, celles que la cible portait déjà comprises, qu'aucun autre volet n'offre plus
/// de sortir de l'idée assemblée ; après un refus, seules restent celles qui n'ont pas été
/// regroupées, dans l'ordre du choix.
pub(super) fn choix_apres_le_regroupement(
    choisies: &[(Captation, i64)],
    issue: &IssueDuRegroupement,
) -> Vec<(Captation, i64)> {
    match issue {
        IssueDuRegroupement::SansRefus => Vec::new(),
        IssueDuRegroupement::Refuse { faites } => choix_apres_un_retrait(choisies, faites),
    }
}

/// Ce que deviennent les choix `choisies` au retrait d'une idée qui porte `captations_de_l_idee` :
/// ses captations les quittent, et elles seules, comme l'idée quitte les lignes cochées ; le noyau
/// refuserait de regrouper une captation d'une idée retirée, et sa case, qu'une idée retirée
/// n'offre pas, ne se décocherait plus.
pub(super) fn choix_apres_un_retrait(
    choisies: &[(Captation, i64)],
    captations_de_l_idee: &[Captation],
) -> Vec<(Captation, i64)> {
    choisies
        .iter()
        .filter(|(captation, _)| !captations_de_l_idee.contains(captation))
        .cloned()
        .collect()
}

/// Ce que deviennent les choix `choisies` quand l'idée du volet se relit, `retiree` si elle l'est,
/// portant `captations` : retirée, par un « Annuler » qui défait son rétablissement comme par toute
/// autre voie, ses captations quittent les choix, comme à son retrait (`choix_apres_un_retrait`) ;
/// sinon, rien ne change.
pub(super) fn choix_a_la_relecture(
    choisies: &[(Captation, i64)],
    retiree: bool,
    captations: &[Captation],
) -> Vec<(Captation, i64)> {
    if retiree {
        choix_apres_un_retrait(choisies, captations)
    } else {
        choisies.to_vec()
    }
}

/// Une frappe d'`Entrée` envoie le champ, la première seulement : tenue, la touche se répète sans
/// rien renvoyer, comme `Ctrl+Z` (R13) ; pendant une composition, elle la valide et n'envoie rien.
pub(super) fn envoi_au_clavier(touche: &str, tenue: bool, en_composition: bool) -> bool {
    touche == "Enter" && !tenue && !en_composition
}

/// Vrai si la touche part d'un champ de texte, reconnu à la cible de l'événement : un
/// `<textarea>`, ou un `<input>` qui n'est ni une case à cocher, ni un bouton radio, ni un bouton.
pub(crate) fn dans_un_champ_de_texte(ev: &leptos::ev::KeyboardEvent) -> bool {
    let Some(cible) = ev.target() else {
        return false;
    };
    if cible.dyn_ref::<HtmlTextAreaElement>().is_some() {
        return true;
    }
    cible.dyn_ref::<HtmlInputElement>().is_some_and(|champ| {
        !matches!(
            champ.type_().as_str(),
            "checkbox"
                | "radio"
                | "button"
                | "submit"
                | "reset"
                | "image"
                | "file"
                | "range"
                | "color"
        )
    })
}

/// L'argument d'une commande, en JSON ; rien s'il ne s'y écrit pas, et l'établi refuse alors la
/// commande, ce que le bandeau dit.
pub(super) fn argument<T: Serialize>(commande: &T) -> Option<serde_json::Value> {
    serde_json::to_value(commande).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boite::tests::decalage_de_paris;
    use commandes::Sorte;

    /// Une prise inventée, d'empreinte `empreinte`.
    fn prise(empreinte: &str) -> Captation {
        Captation {
            sorte: Sorte::Prise,
            empreinte: empreinte.to_string(),
        }
    }

    /// Deux prises choisies, de deux idées nées le 25 octobre 2026 : l'une à 0 h 30 UTC, à l'heure
    /// d'été, l'autre à 9 h UTC, à l'heure d'hiver.
    fn deux_prises_choisies() -> [(Captation, i64); 2] {
        [
            (prise("prise-a"), 1_792_888_200),
            (prise("prise-b"), 1_792_918_800),
        ]
    }

    /// La naissance de la cible : le 17 novembre 2026 à 9 h UTC, à l'heure d'hiver.
    const LE_DE_LA_CIBLE: i64 = 1_794_906_000;

    #[test]
    fn regrouper_envoie_une_commande_par_captation_choisie() {
        // Un `Regrouper` par prise choisie, dans l'ordre du choix, vers la cible : chacun date la
        // cible au décalage de sa naissance, et la source au décalage de la sienne, jamais à celui
        // du geste.
        let choisies = deux_prises_choisies();
        assert_eq!(
            commandes_de_regroupement(&choisies, "cible", LE_DE_LA_CIBLE, &[], decalage_de_paris),
            vec![
                Regrouper {
                    captation: prise("prise-a"),
                    cible: "cible".to_string(),
                    decalage_minutes: 60,
                    decalage_source_minutes: 120,
                },
                Regrouper {
                    captation: prise("prise-b"),
                    cible: "cible".to_string(),
                    decalage_minutes: 60,
                    decalage_source_minutes: 60,
                },
            ]
        );
        // Choisies dans l'autre ordre, elles partent dans l'autre ordre.
        let [a, b] = choisies;
        let ordre: Vec<String> =
            commandes_de_regroupement(&[b, a], "cible", LE_DE_LA_CIBLE, &[], decalage_de_paris)
                .into_iter()
                .map(|commande| commande.captation.empreinte)
                .collect();
        assert_eq!(ordre, ["prise-b", "prise-a"]);
    }

    #[test]
    fn une_captation_deja_dans_la_cible_ne_se_regroupe_pas() {
        // La cible porte déjà la prise A : seule B part, et « Regrouper ici » n'en compte qu'une.
        let choisies = deux_prises_choisies();
        let deja = [prise("prise-a")];
        let commandes =
            commandes_de_regroupement(&choisies, "cible", LE_DE_LA_CIBLE, &deja, decalage_de_paris);
        let parties: Vec<Captation> = commandes
            .into_iter()
            .map(|commande| commande.captation)
            .collect();
        assert_eq!(parties, [prise("prise-b")]);
        assert_eq!(a_regrouper_dans(&choisies, &deja).count(), 1);
        // La cible les porte toutes : rien ne part, et rien n'est à regrouper.
        let toutes = [prise("prise-b"), prise("prise-a")];
        assert_eq!(
            commandes_de_regroupement(
                &choisies,
                "cible",
                LE_DE_LA_CIBLE,
                &toutes,
                decalage_de_paris
            ),
            Vec::<Regrouper>::new()
        );
        assert_eq!(a_regrouper_dans(&choisies, &toutes).count(), 0);
    }

    /// Trois prises choisies : A et C de l'idée A, née à l'heure d'été, B de l'idée B.
    fn trois_prises_choisies() -> Vec<(Captation, i64)> {
        vec![
            (prise("prise-a"), 1_792_888_200),
            (prise("prise-b"), 1_792_918_800),
            (prise("prise-c"), 1_792_888_200),
        ]
    }

    #[test]
    fn apres_un_regroupement_sans_refus_les_choix_se_vident_tous() {
        // Sacha choisit A dans l'idée A, et C dans l'idée C, puis « Regrouper ici (1) » dans le
        // volet de C n'envoie que A. Fait sans refus, il vide tous les choix, C comprise, que la
        // cible portait déjà : aucun autre volet n'offre plus de la sortir de l'idée assemblée.
        let choisies = [
            (prise("prise-a"), 1_792_888_200),
            (prise("prise-c"), 1_792_918_800),
        ];
        assert_eq!(
            choix_apres_le_regroupement(&choisies, &IssueDuRegroupement::SansRefus),
            Vec::<(Captation, i64)>::new()
        );
    }

    #[test]
    fn apres_un_refus_seules_restent_les_captations_non_regroupees() {
        // A regroupée, puis B refusée : le regroupement s'arrête ; A quitte les choix, B et C y
        // restent, dans l'ordre du choix, chacune avec la naissance de son idée.
        let issue = IssueDuRegroupement::Refuse {
            faites: vec![prise("prise-a")],
        };
        assert_eq!(
            choix_apres_le_regroupement(&trois_prises_choisies(), &issue),
            vec![
                (prise("prise-b"), 1_792_918_800),
                (prise("prise-c"), 1_792_888_200),
            ]
        );
        // Refusé dès le premier `Regrouper` : rien ne quitte les choix.
        let des_le_premier = IssueDuRegroupement::Refuse { faites: Vec::new() };
        assert_eq!(
            choix_apres_le_regroupement(&trois_prises_choisies(), &des_le_premier),
            trois_prises_choisies()
        );
    }

    #[test]
    fn au_retrait_d_une_idee_ses_captations_quittent_les_choix() {
        // L'idée A, retirée, porte A, C et une prise non choisie : A et C quittent les choix, et
        // elles seules ; B, d'une autre idée, reste. Le noyau refuserait de les regrouper.
        let de_l_idee_retiree = [prise("prise-a"), prise("prise-c"), prise("prise-z")];
        assert_eq!(
            choix_apres_un_retrait(&trois_prises_choisies(), &de_l_idee_retiree),
            vec![(prise("prise-b"), 1_792_918_800)]
        );
        // Une idée qui ne porte aucune captation choisie ne change rien.
        assert_eq!(
            choix_apres_un_retrait(&trois_prises_choisies(), &[prise("prise-z")]),
            trois_prises_choisies()
        );
    }

    #[test]
    fn une_idee_relue_retiree_quitte_les_choix_meme_par_annuler() {
        // « Annuler » défait le rétablissement de l'idée A, qui redevient retirée : relue dans le
        // volet, retirée, elle ôte ses captations des choix, comme à son retrait. Relue non
        // retirée, elle ne change rien.
        let de_l_idee_a = [prise("prise-a"), prise("prise-c")];
        assert_eq!(
            choix_a_la_relecture(&trois_prises_choisies(), true, &de_l_idee_a),
            vec![(prise("prise-b"), 1_792_918_800)]
        );
        assert_eq!(
            choix_a_la_relecture(&trois_prises_choisies(), false, &de_l_idee_a),
            trois_prises_choisies()
        );
    }

    #[test]
    fn une_touche_tenue_n_envoie_rien() {
        // La première frappe d'`Entrée` envoie le champ ; tenue, la touche se répète sans rien
        // renvoyer, comme `Ctrl+Z`.
        assert!(envoi_au_clavier("Enter", false, false));
        assert!(!envoi_au_clavier("Enter", true, false));
        // Pendant une composition (un accent en cours), `Entrée` la valide et n'envoie rien.
        assert!(!envoi_au_clavier("Enter", false, true));
        assert!(!envoi_au_clavier("a", false, false));
        assert!(!envoi_au_clavier("Tab", false, false));
    }

    #[test]
    fn ctrl_z_n_annule_un_geste_que_hors_d_un_champ() {
        assert!(ctrl_z_annule("z", true, false));
        // `Ctrl+Maj+Z` donne « Z ».
        assert!(ctrl_z_annule("Z", true, false));
        assert!(!ctrl_z_annule("z", true, true));
        assert!(!ctrl_z_annule("z", false, false));
        assert!(!ctrl_z_annule("y", true, false));
    }

    #[test]
    fn cap01_4_noter_se_fait_en_un_geste_sans_titre() {
        // Une part de CAP-01 · 4 : à l'établi, `Entrée` dans le champ note l'idée, sans demande de
        // titre ; la capture du carnet vient au lot 2.
        assert_eq!(
            note_a_envoyer("Une idée de pont", "Enter", 60),
            Some(Noter {
                texte: "Une idée de pont".to_string(),
                decalage_minutes: 60
            })
        );
        assert_eq!(note_a_envoyer("Une idée de pont", "a", 60), None);
        assert_eq!(note_a_envoyer("Une idée de pont", "Tab", 60), None);
        assert_eq!(note_a_envoyer(" \t  ", "Enter", 60), None);
        assert_eq!(note_a_envoyer("", "Enter", 60), None);
        // La note part sans ses blancs autour, avec le décalage du geste.
        assert_eq!(
            note_a_envoyer("  Une idée de pont ", "Enter", -300),
            Some(Noter {
                texte: "Une idée de pont".to_string(),
                decalage_minutes: -300
            })
        );
    }

    #[test]
    fn relier_les_cochees_date_chaque_idee_a_sa_naissance() {
        // L'une née le 24 octobre 2026 à 22 h 30 UTC, à l'heure d'été ; l'autre le 17 novembre
        // à 9 h UTC, à l'heure d'hiver.
        let a = ("idee-a".to_string(), 1_792_881_000);
        let b = ("idee-b".to_string(), 1_794_906_000);
        assert_eq!(
            relier_les_cochees(&[a.clone(), b.clone()], decalage_de_paris),
            Some(Relier {
                a: "idee-a".to_string(),
                b: "idee-b".to_string(),
                decalage_minutes: 120,
                decalage_b_minutes: 60,
            })
        );
        assert_eq!(
            relier_les_cochees(std::slice::from_ref(&a), decalage_de_paris),
            None
        );
        assert_eq!(
            relier_les_cochees(
                &[a, b, ("idee-c".to_string(), 1_793_750_400)],
                decalage_de_paris
            ),
            None
        );
    }

    #[test]
    fn delier_depuis_le_volet_date_chaque_bout() {
        // L'idée du volet née le 24 octobre 2026 à 22 h 30 UTC, l'autre bout le 17 novembre à
        // 9 h UTC : chacun au décalage de son instant, jamais à celui du geste.
        assert_eq!(
            deliaison(
                ("idee-du-volet".to_string(), Some(1_792_881_000)),
                ("autre-bout".to_string(), Some(1_794_906_000)),
                decalage_de_paris,
                -300,
            ),
            Relier {
                a: "idee-du-volet".to_string(),
                b: "autre-bout".to_string(),
                decalage_minutes: 120,
                decalage_b_minutes: 60,
            }
        );
        // Un bout dont la naissance ne s'est pas lue prend le décalage du geste : la limite.
        let sans_naissance = deliaison(
            ("idee-du-volet".to_string(), Some(1_792_881_000)),
            ("autre-bout".to_string(), None),
            decalage_de_paris,
            -300,
        );
        assert_eq!(
            (
                sans_naissance.decalage_minutes,
                sans_naissance.decalage_b_minutes
            ),
            (120, -300)
        );
        let volet_sans_naissance = deliaison(
            ("idee-du-volet".to_string(), None),
            ("autre-bout".to_string(), Some(1_794_906_000)),
            decalage_de_paris,
            -300,
        );
        assert_eq!(
            (
                volet_sans_naissance.decalage_minutes,
                volet_sans_naissance.decalage_b_minutes
            ),
            (-300, 60)
        );
    }
}
