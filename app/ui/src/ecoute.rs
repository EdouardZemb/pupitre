//! La vue d'une idée importée et la lecture simple (CAP-03 · 12 ; § 40 · 7.5) : ce que le volet
//! de l'idée montre de chaque captation, sa ligne dans le volet (R25) : son titre, ses noms, son
//! origine déclarée et ses faits, en mots, un fait absent écrit `—` ; le type d'un stem, jamais
//! dit par son seul glyphe ; l'adresse où le protocole sert l'audio d'une prise ou d'un stem ; et
//! le constat d'une prise que la lecture simple de l'appareil ne sait pas jouer, sans erreur. Des
//! règles pures : l'écran demande `canPlayType` à l'appareil, d'un format qui a un type
//! (`type_a_demander`), et passe sa réponse ; l'évènement `error` d'un élément audio passe la
//! captation montrée à `apres_une_erreur`. Aucun identifiant ni empreinte dans un texte montré :
//! l'empreinte ne sert qu'à l'adresse.

use commandes::{
    CaptationVue, FaitsDUneCaptation, MidiVu, OrigineDeclaree, Sorte, StemVu, TexteLu, TypeDeStem,
    TypeVu,
};
use noyau::donnees::boite::duree_affichee;
use noyau::donnees::protocole::type_du_format;

use crate::import::{groupe, nombre};

/// « Lecture impossible sur cet appareil. » (CAP-03 · 12).
pub(crate) const LECTURE_IMPOSSIBLE: &str = "Lecture impossible sur cet appareil.";

/// Ce que dit un texte versé que l'établi ne décode pas, ni en UTF-8 ni en UTF-16 avec sa marque
/// (CAP-03, cas limites).
const TEXTE_ILLISIBLE: &str = "Ce texte versé est illisible.";

/// Ce qu'écrit une valeur absente : un tiret cadratin, jamais un blanc (§ 50 · 4.1).
const ABSENT: &str = "—";

/// Les douze types d'un stem, dans l'ordre de la liste « Choisir le type » (question 18).
pub(crate) const TYPES_DE_STEM: [TypeDeStem; 12] = [
    TypeDeStem::Voix,
    TypeDeStem::Choeurs,
    TypeDeStem::Batterie,
    TypeDeStem::Percussions,
    TypeDeStem::Basse,
    TypeDeStem::Guitare,
    TypeDeStem::Clavier,
    TypeDeStem::Cordes,
    TypeDeStem::Cuivres,
    TypeDeStem::Synthe,
    TypeDeStem::Effets,
    TypeDeStem::Autre,
];

/// L'adresse d'une captation servie par le protocole : `http://captation.localhost/<empreinte>`
/// (§ 40 · 7.5).
pub(crate) fn adresse(empreinte: &str) -> String {
    format!("http://captation.localhost/{empreinte}")
}

/// Vrai si l'appareil dit pouvoir lire : `canPlayType` rend `"maybe"` ou `"probably"` ; `""`,
/// faux, comme toute autre réponse.
pub(crate) fn lisible_par_l_appareil(reponse: &str) -> bool {
    matches!(reponse, "maybe" | "probably")
}

/// Le type à demander à l'appareil (`canPlayType`) pour un audio de faits `faits` : celui de son
/// format (`type_du_format`) ; `None` sans format (un fichier illisible), ou d'un format sans
/// type, un `caf` et un `wma` compris : l'écran ne demande rien (R3).
pub(crate) fn type_a_demander(faits: &FaitsDUneCaptation) -> Option<&'static str> {
    faits.format.as_deref().and_then(type_du_format)
}

/// Ce que montre une captation, sa ligne dans le volet de l'idée (R25) : ses lignes (« Nom
/// d'origine : … », « Autres noms : … », l'origine, puis chaque fait, un fait absent écrit `—`),
/// l'adresse à écouter, ou le constat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CaptationMontree {
    pub(crate) lignes: Vec<String>,
    pub(crate) ecoute: Option<String>,
    pub(crate) constat: Option<&'static str>,
}

/// Ce qu'est ce que montre une ligne, qui dit ses faits : une prise, un stem, une prise en stems,
/// un MIDI ou un texte versé.
#[derive(Clone, Copy)]
enum Genre {
    Prise,
    Stem,
    PriseEnStems,
    Midi,
    Texte,
}

/// « Nom d'origine : … », le premier nom vu, et « Autres noms : … », les autres, dans l'ordre de
/// leurs octets, séparés par une virgule ; `—` pour l'un ou l'autre absent.
fn lignes_des_noms(noms: &[String]) -> [String; 2] {
    let (premier, autres) = match noms.split_first() {
        Some((premier, autres)) => (premier.as_str(), autres.join(", ")),
        None => (ABSENT, String::new()),
    };
    let autres = if autres.is_empty() {
        ABSENT.to_string()
    } else {
        autres
    };
    [
        format!("Nom d'origine : {premier}"),
        format!("Autres noms : {autres}"),
    ]
}

/// `n` groupé (`groupe`), suivi de `unite` ; `—` sans `n`, sans unité.
fn nombre_ou_tiret(n: Option<u64>, unite: &str) -> String {
    match n {
        Some(n) => format!("{}{unite}", groupe(n)),
        None => ABSENT.to_string(),
    }
}

/// Les faits que dit une ligne du genre `genre`, chacun en mots, un fait absent écrit `—`, les
/// nombres groupés comme partout à l'écran : d'une prise, « Format : wav », « Durée : 0:01 »,
/// « Canaux : 2 », « Fréquence : 44 100 Hz » et « Bits : 16 », les faits de son en-tête ; d'un
/// stem, son format et sa durée, les seuls faits que porte son entrée dans la prise ; d'une prise
/// en stems, sa durée, celle de son stem le plus long, chaque stem disant les siens ; d'un MIDI,
/// « Format : smf1 » et « Division : 480 » ; d'un texte versé, son format.
fn lignes_des_faits(faits: &FaitsDUneCaptation, genre: Genre) -> Vec<String> {
    let le_format = || format!("Format : {}", faits.format.as_deref().unwrap_or(ABSENT));
    let la_duree = || format!("Durée : {}", duree_affichee(faits.duree_ms));
    match genre {
        Genre::Prise => vec![
            le_format(),
            la_duree(),
            format!(
                "Canaux : {}",
                nombre_ou_tiret(faits.canaux.map(u64::from), "")
            ),
            format!(
                "Fréquence : {}",
                nombre_ou_tiret(faits.frequence.map(u64::from), " Hz")
            ),
            format!("Bits : {}", nombre_ou_tiret(faits.bits.map(u64::from), "")),
        ],
        Genre::Stem => vec![le_format(), la_duree()],
        Genre::PriseEnStems => vec![la_duree()],
        Genre::Midi => vec![
            le_format(),
            format!(
                "Division : {}",
                nombre_ou_tiret(faits.division.map(u64::from), "")
            ),
        ],
        Genre::Texte => vec![le_format()],
    }
}

/// L'adresse à écouter, ou le constat, de l'audio d'empreinte `empreinte` et de faits `faits`,
/// `reponse` ce que `canPlayType` a rendu pour son type : l'adresse si son format a un type et que
/// l'appareil dit pouvoir le lire ; sinon le constat, sans adresse, un audio sans format ou d'un
/// format sans type compris, même si une réponse venait (R3).
fn ecoute_ou_constat(
    empreinte: &str,
    faits: &FaitsDUneCaptation,
    reponse: Option<&str>,
) -> (Option<String>, Option<&'static str>) {
    let lisible = type_a_demander(faits).is_some() && reponse.is_some_and(lisible_par_l_appareil);
    if lisible {
        (Some(adresse(empreinte)), None)
    } else {
        (None, Some(LECTURE_IMPOSSIBLE))
    }
}

/// La captation `vue` montrée, `reponse` ce que `canPlayType` a rendu pour son type ; `None` sans
/// type (`type_du_format`, un `caf` et un `wma` compris) : le constat, sans le demander (R3). Une
/// prise s'écoute, ou dit le constat ; une prise en stems ne s'écoute qu'en ses stems
/// (`stem_montre`), un MIDI et un texte versé ne s'écoutent pas : ni adresse, ni constat. Une
/// valeur, jamais une erreur.
pub(crate) fn captation_montree(vue: &CaptationVue, reponse: Option<&str>) -> CaptationMontree {
    let genre = match vue.captation.sorte {
        Sorte::Prise if vue.stems.is_empty() => Genre::Prise,
        Sorte::Prise => Genre::PriseEnStems,
        Sorte::MidiVerseSeul => Genre::Midi,
        Sorte::TexteVerse => Genre::Texte,
    };
    let mut lignes = Vec::from(lignes_des_noms(&vue.noms));
    lignes.push(origine_en_mots(&vue.origine));
    lignes.extend(lignes_des_faits(&vue.faits, genre));
    let (ecoute, constat) = match genre {
        Genre::Prise => ecoute_ou_constat(&vue.captation.empreinte, &vue.faits, reponse),
        _ => (None, None),
    };
    CaptationMontree {
        lignes,
        ecoute,
        constat,
    }
}

/// Le stem `stem` montré, `reponse` ce que `canPlayType` a rendu pour son type : ses noms et ses
/// faits, l'adresse à écouter, ou le constat, comme une prise : chaque stem s'écoute seul. La vue
/// d'un stem ne porte pas d'origine, que dit sa prise ; son type se dit à part (`type_en_mots`).
pub(crate) fn stem_montre(stem: &StemVu, reponse: Option<&str>) -> CaptationMontree {
    let mut lignes = Vec::from(lignes_des_noms(&stem.noms));
    lignes.extend(lignes_des_faits(&stem.faits, Genre::Stem));
    let (ecoute, constat) = ecoute_ou_constat(&stem.empreinte, &stem.faits, reponse);
    CaptationMontree {
        lignes,
        ecoute,
        constat,
    }
}

/// Les lignes du MIDI d'un stem : ses noms, puis son format et sa division.
pub(crate) fn lignes_du_midi(midi: &MidiVu) -> Vec<String> {
    let mut lignes = Vec::from(lignes_des_noms(&midi.noms));
    lignes.extend(lignes_des_faits(&midi.faits, Genre::Midi));
    lignes
}

/// La captation montrée après l'évènement `error` de son élément audio : le constat, sans adresse.
pub(crate) fn apres_une_erreur(montree: CaptationMontree) -> CaptationMontree {
    CaptationMontree {
        ecoute: None,
        constat: Some(LECTURE_IMPOSSIBLE),
        ..montree
    }
}

/// L'origine en mots : « Origine : de la main de Sacha », « Origine : générée par Atelier inventé,
/// Forge », « Origine : — ».
pub(crate) fn origine_en_mots(origine: &OrigineDeclaree) -> String {
    match origine {
        OrigineDeclaree::Aucune => format!("Origine : {ABSENT}"),
        OrigineDeclaree::Main => "Origine : de la main de Sacha".to_string(),
        OrigineDeclaree::Generee { noms } if noms.is_empty() => {
            format!("Origine : générée par {ABSENT}")
        }
        OrigineDeclaree::Generee { noms } => format!("Origine : générée par {}", noms.join(", ")),
    }
}

/// Les douze types d'un stem, dans les deux sens, douze bras chacun (balayage Q12) : le libellé
/// d'un `commandes::TypeDeStem` (« chœurs » pour `Choeurs`), le même que le noyau écrit
/// (`stems::TypeDeStem::libelle`).
pub(crate) fn libelle_du_type(type_de_stem: TypeDeStem) -> &'static str {
    match type_de_stem {
        TypeDeStem::Voix => "voix",
        TypeDeStem::Choeurs => "chœurs",
        TypeDeStem::Batterie => "batterie",
        TypeDeStem::Percussions => "percussions",
        TypeDeStem::Basse => "basse",
        TypeDeStem::Guitare => "guitare",
        TypeDeStem::Clavier => "clavier",
        TypeDeStem::Cordes => "cordes",
        TypeDeStem::Cuivres => "cuivres",
        TypeDeStem::Synthe => "synthé",
        TypeDeStem::Effets => "effets",
        TypeDeStem::Autre => "autre",
    }
}

/// Le type que choisit « Choisir le type » d'après son libellé (`libelle_du_type`) ; `None` pour
/// tout autre texte, la valeur stockée d'un type (`choeurs`) comprise.
pub(crate) fn type_du_libelle(libelle: &str) -> Option<TypeDeStem> {
    let type_de_stem = match libelle {
        "voix" => TypeDeStem::Voix,
        "chœurs" => TypeDeStem::Choeurs,
        "batterie" => TypeDeStem::Batterie,
        "percussions" => TypeDeStem::Percussions,
        "basse" => TypeDeStem::Basse,
        "guitare" => TypeDeStem::Guitare,
        "clavier" => TypeDeStem::Clavier,
        "cordes" => TypeDeStem::Cordes,
        "cuivres" => TypeDeStem::Cuivres,
        "synthé" => TypeDeStem::Synthe,
        "effets" => TypeDeStem::Effets,
        "autre" => TypeDeStem::Autre,
        _ => return None,
    };
    Some(type_de_stem)
}

/// Le type d'un stem : son texte, son nom accessible, et s'il s'écrit en italique (question 18 ;
/// § 50 · 4.1 et 4.2). Proposé, en attente : « ~ voix », « voix, en attente », en italique ;
/// gardé : « ⇣ voix », « voix, venu d'un fichier » ; choisi, saisi : « voix », sans glyphe. Le nom
/// accessible ne porte jamais de glyphe : `~` et `⇣` ne disent rien seuls.
pub(crate) fn type_en_mots(type_vu: &TypeVu) -> (String, String, bool) {
    match type_vu {
        TypeVu::Propose(type_de_stem) => {
            let libelle = libelle_du_type(type_de_stem.clone());
            (
                format!("~ {libelle}"),
                format!("{libelle}, en attente"),
                true,
            )
        }
        TypeVu::Garde(type_de_stem) => {
            let libelle = libelle_du_type(type_de_stem.clone());
            (
                format!("⇣ {libelle}"),
                format!("{libelle}, venu d'un fichier"),
                false,
            )
        }
        TypeVu::Choisi(type_de_stem) => {
            let libelle = libelle_du_type(type_de_stem.clone());
            (libelle.to_string(), libelle.to_string(), false)
        }
    }
}

/// Le texte versé à montrer : le texte tel quel, ou « Ce texte versé est illisible. ».
pub(crate) fn texte_a_montrer(lu: &TexteLu) -> String {
    lu.texte
        .clone()
        .unwrap_or_else(|| TEXTE_ILLISIBLE.to_string())
}

/// Le titre d'une captation dans le volet de l'idée, sa sorte et son format : « Prise · wav »,
/// « MIDI versé · smf1 », « Texte versé · chordpro », `—` sans format ; d'une prise en stems,
/// « Prise en stems · 10 stems », au singulier jusqu'à un.
pub(crate) fn titre_de_la_captation(vue: &CaptationVue) -> String {
    let format = vue.faits.format.as_deref().unwrap_or(ABSENT);
    match vue.captation.sorte {
        Sorte::Prise if !vue.stems.is_empty() => format!(
            "Prise en stems · {}",
            nombre(vue.stems.len() as u64, "stem", "stems")
        ),
        Sorte::Prise => format!("Prise · {format}"),
        Sorte::MidiVerseSeul => format!("MIDI versé · {format}"),
        Sorte::TexteVerse => format!("Texte versé · {format}"),
    }
}

/// Le titre d'un stem : « Stem · wav », `—` sans format.
pub(crate) fn titre_du_stem(stem: &StemVu) -> String {
    format!("Stem · {}", stem.faits.format.as_deref().unwrap_or(ABSENT))
}

/// Le nom de l'élément audio d'un audio de noms vus `noms` : « Écouter « Démo 1.wav » », par son
/// premier nom vu ; sans nom, « Écouter » suivi de `sans_nom`, « cette prise » ou « ce stem »
/// (question 26).
pub(crate) fn nom_de_l_ecoute(noms: &[String], sans_nom: &str) -> String {
    match noms.first() {
        Some(nom) => format!("Écouter « {nom} »"),
        None => format!("Écouter {sans_nom}"),
    }
}

/// La clé d'une captation dans le volet de l'idée : son empreinte, rien de ce qu'un geste change
/// (son origine, le type d'un stem). Quand l'idée se relit, la captation garde sa ligne montée,
/// son écoute et son texte lu, et le focus qu'elle porte y reste.
pub(crate) fn cle_d_une_captation(vue: &CaptationVue) -> String {
    vue.captation.empreinte.clone()
}

/// La clé d'un stem dans sa prise : son empreinte, et non son type, que « Garder » et « Choisir
/// ce type » changent.
pub(crate) fn cle_d_un_stem(stem: &StemVu) -> String {
    stem.empreinte.clone()
}

/// La captation de clé `cle` (`cle_d_une_captation`) parmi les captations `vues` de l'idée
/// relue : sa vue d'après la lecture, son origine comprise ; `None` si l'idée ne la porte plus.
pub(crate) fn captation_relue(vues: &[CaptationVue], cle: &str) -> Option<CaptationVue> {
    vues.iter()
        .find(|vue| vue.captation.empreinte == cle)
        .cloned()
}

/// Le stem de clé `cle` (`cle_d_un_stem`) parmi les stems `stems` de sa prise relue : sa vue
/// d'après la lecture, son type compris ; `None` s'il n'est plus dans la prise.
pub(crate) fn stem_relu(stems: &[StemVu], cle: &str) -> Option<StemVu> {
    stems.iter().find(|stem| stem.empreinte == cle).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use commandes::{
        Captation, CaptationVue, FaitsDUneCaptation, MidiVu, OrigineDeclaree, Sorte, StemVu,
        TexteLu, TypeDeStem, TypeVu,
    };

    /// Des empreintes inventées, chacune de 64 caractères hexadécimaux minuscules.
    const EMPREINTE: &str = "3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a";
    const STEM: &str = "5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e5c1e";
    const MIDI: &str = "b07db07db07db07db07db07db07db07db07db07db07db07db07db07db07db07d";
    const AUTRE: &str = "e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2e4d2";

    /// Aucun fait : ceux d'un fichier illisible, son format compris.
    fn sans_fait() -> FaitsDUneCaptation {
        FaitsDUneCaptation {
            format: None,
            duree_ms: None,
            codage: None,
            canaux: None,
            frequence: None,
            bits: None,
            division: None,
        }
    }

    /// Les faits d'un WAV inventé : une seconde, deux canaux, à 44 100 Hz, sur 16 bits.
    fn wav() -> FaitsDUneCaptation {
        FaitsDUneCaptation {
            format: Some("wav".to_string()),
            duree_ms: Some(1_000),
            codage: Some(1),
            canaux: Some(2),
            frequence: Some(44_100),
            bits: Some(16),
            division: None,
        }
    }

    /// Les faits d'un format seul.
    fn format(format: &str) -> FaitsDUneCaptation {
        FaitsDUneCaptation {
            format: Some(format.to_string()),
            ..sans_fait()
        }
    }

    fn textes(textes: &[&str]) -> Vec<String> {
        textes.iter().map(|texte| texte.to_string()).collect()
    }

    /// La vue d'une captation inventée de la sorte `sorte`, sans stem.
    fn captation(
        sorte: Sorte,
        faits: FaitsDUneCaptation,
        noms: &[&str],
        origine: OrigineDeclaree,
    ) -> CaptationVue {
        CaptationVue {
            captation: Captation {
                sorte,
                empreinte: EMPREINTE.to_string(),
            },
            faits,
            noms: textes(noms),
            origine,
            stems: Vec::new(),
        }
    }

    /// Un stem inventé, `Jeu A/voix.wav`, de trois secondes, au type proposé, avec son MIDI.
    fn voix() -> StemVu {
        StemVu {
            empreinte: STEM.to_string(),
            faits: FaitsDUneCaptation {
                duree_ms: Some(3_000),
                ..format("wav")
            },
            noms: textes(&["Jeu A/voix.wav"]),
            type_de_stem: TypeVu::Propose(TypeDeStem::Voix),
            midi: Some(MidiVu {
                empreinte: MIDI.to_string(),
                faits: FaitsDUneCaptation {
                    division: Some(480),
                    ..format("smf1")
                },
                noms: textes(&["Jeu A/voix.mid"]),
            }),
        }
    }

    #[test]
    fn cap03_12_une_prise_que_l_appareil_ne_sait_pas_jouer_montre_ses_faits() {
        // Une prise `aiff`, sans durée : son format a un type, que l'écran demande à l'appareil.
        let pont = captation(
            Sorte::Prise,
            format("aiff"),
            &["Démos/Pont.aiff"],
            OrigineDeclaree::Aucune,
        );
        assert_eq!(type_a_demander(&pont.faits), Some("audio/aiff"));
        // L'appareil ne sait pas la jouer (`""`) : ses faits, dont « Nom d'origine :
        // Démos/Pont.aiff », « Format : aiff » et « Durée : — », et le constat, sans adresse.
        let muette = captation_montree(&pont, Some(""));
        assert_eq!(
            muette,
            CaptationMontree {
                lignes: textes(&[
                    "Nom d'origine : Démos/Pont.aiff",
                    "Autres noms : —",
                    "Origine : —",
                    "Format : aiff",
                    "Durée : —",
                    "Canaux : —",
                    "Fréquence : —",
                    "Bits : —",
                ]),
                ecoute: None,
                constat: Some(LECTURE_IMPOSSIBLE),
            }
        );
        assert_eq!(LECTURE_IMPOSSIBLE, "Lecture impossible sur cet appareil.");
        // L'appareil dit pouvoir la jouer (`"maybe"`) : l'adresse, et aucun constat.
        let lisible = captation_montree(&pont, Some("maybe"));
        assert_eq!(lisible.lignes, muette.lignes);
        assert_eq!(
            lisible.ecoute.as_deref(),
            Some(
                "http://captation.localhost/\
                 3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a"
            )
        );
        assert_eq!(lisible.constat, None);
        // Sa lecture échoue (`error`) : le constat, sans adresse, les mêmes lignes.
        assert_eq!(apres_une_erreur(lisible), muette);
        // Une prise `wma` : son format n'a pas de type, et l'écran ne demande pas `canPlayType` ;
        // le constat, sans adresse (question 27 ; R3).
        let wma = captation(
            Sorte::Prise,
            format("wma"),
            &["Démos/Pont.wma"],
            OrigineDeclaree::Aucune,
        );
        assert_eq!(type_a_demander(&wma.faits), None);
        let montree = captation_montree(&wma, None);
        assert_eq!(montree.ecoute, None);
        assert_eq!(montree.constat, Some(LECTURE_IMPOSSIBLE));
        assert!(montree.lignes.contains(&"Format : wma".to_string()));
        // Une réponse venue malgré tout ne fait pas écouter un format sans type, `caf` compris.
        assert_eq!(captation_montree(&wma, Some("probably")).ecoute, None);
        let caf = captation(Sorte::Prise, format("caf"), &[], OrigineDeclaree::Aucune);
        assert_eq!(type_a_demander(&caf.faits), None);
        assert_eq!(
            captation_montree(&caf, None).constat,
            Some(LECTURE_IMPOSSIBLE)
        );
    }

    #[test]
    fn lisible_par_l_appareil_ne_vaut_que_maybe_ou_probably() {
        assert!(lisible_par_l_appareil("maybe"));
        assert!(lisible_par_l_appareil("probably"));
        for reponse in ["", "no", "MAYBE", "Probably", " maybe"] {
            assert!(!lisible_par_l_appareil(reponse), "{reponse:?}");
        }
    }

    #[test]
    fn les_faits_se_disent_en_mots_et_un_absent_par_un_tiret() {
        // Une prise WAV, sous trois noms, déclarée de la main de Sacha.
        let demo = captation(
            Sorte::Prise,
            wav(),
            &[
                "Démos/Démo 1.wav",
                "Copies/Démo 1.wav",
                "Vieilles/Démo 1.wav",
            ],
            OrigineDeclaree::Main,
        );
        assert_eq!(type_a_demander(&demo.faits), Some("audio/wav"));
        assert_eq!(
            captation_montree(&demo, Some("probably")).lignes,
            textes(&[
                "Nom d'origine : Démos/Démo 1.wav",
                "Autres noms : Copies/Démo 1.wav, Vieilles/Démo 1.wav",
                "Origine : de la main de Sacha",
                "Format : wav",
                "Durée : 0:01",
                "Canaux : 2",
                "Fréquence : 44\u{a0}100 Hz",
                "Bits : 16",
            ])
        );
        // Un MIDI versé seul : son format et sa division ; il ne s'écoute pas par la lecture
        // simple : ni adresse, ni constat.
        let pont = captation(
            Sorte::MidiVerseSeul,
            FaitsDUneCaptation {
                division: Some(480),
                ..format("smf1")
            },
            &["Démos/Pont.mid"],
            OrigineDeclaree::Aucune,
        );
        let montre = captation_montree(&pont, None);
        assert_eq!(
            montre.lignes,
            textes(&[
                "Nom d'origine : Démos/Pont.mid",
                "Autres noms : —",
                "Origine : —",
                "Format : smf1",
                "Division : 480",
            ])
        );
        assert_eq!((montre.ecoute, montre.constat), (None, None));
        // Un texte versé : son format.
        let texte = captation(
            Sorte::TexteVerse,
            format("chordpro"),
            &["Textes/Pont du soir.cho"],
            OrigineDeclaree::Aucune,
        );
        let montre = captation_montree(&texte, None);
        assert_eq!(montre.lignes[3..], ["Format : chordpro".to_string()]);
        assert_eq!((montre.ecoute, montre.constat), (None, None));
        // Un illisible, versé sans aucun fait, son format compris, et ici sans nom : `—` à chaque
        // fait ; sans format, une prise ne s'écoute pas.
        let abimee = captation(Sorte::Prise, sans_fait(), &[], OrigineDeclaree::Aucune);
        let montree = captation_montree(&abimee, None);
        assert_eq!(
            montree.lignes,
            textes(&[
                "Nom d'origine : —",
                "Autres noms : —",
                "Origine : —",
                "Format : —",
                "Durée : —",
                "Canaux : —",
                "Fréquence : —",
                "Bits : —",
            ])
        );
        assert_eq!(type_a_demander(&abimee.faits), None);
        assert_eq!(montree.constat, Some(LECTURE_IMPOSSIBLE));
        for sorte in [Sorte::MidiVerseSeul, Sorte::TexteVerse] {
            let illisible = captation(sorte, sans_fait(), &[], OrigineDeclaree::Aucune);
            for ligne in &captation_montree(&illisible, None).lignes {
                assert!(ligne.ends_with(" : —"), "{ligne}");
            }
        }
        // Les grands nombres se groupent, comme tout nombre à l'écran.
        let haute = captation(
            Sorte::Prise,
            FaitsDUneCaptation {
                frequence: Some(192_000),
                ..wav()
            },
            &[],
            OrigineDeclaree::Aucune,
        );
        assert!(
            captation_montree(&haute, None)
                .lignes
                .contains(&"Fréquence : 192\u{a0}000 Hz".to_string())
        );
    }

    #[test]
    fn l_origine_se_dit_en_mots() {
        assert_eq!(origine_en_mots(&OrigineDeclaree::Aucune), "Origine : —");
        assert_eq!(
            origine_en_mots(&OrigineDeclaree::Main),
            "Origine : de la main de Sacha"
        );
        assert_eq!(
            origine_en_mots(&OrigineDeclaree::Generee {
                noms: textes(&["Atelier inventé", "Forge"])
            }),
            "Origine : générée par Atelier inventé, Forge"
        );
        assert_eq!(
            origine_en_mots(&OrigineDeclaree::Generee {
                noms: textes(&["Atelier inventé"])
            }),
            "Origine : générée par Atelier inventé"
        );
        // La ligne de l'origine suit les noms, dans la captation montrée.
        let generee = captation(
            Sorte::Prise,
            wav(),
            &["Générées/Boucle 1.wav"],
            OrigineDeclaree::Generee {
                noms: textes(&["Atelier inventé"]),
            },
        );
        assert_eq!(
            captation_montree(&generee, None).lignes[2],
            "Origine : générée par Atelier inventé"
        );
    }

    #[test]
    fn le_type_d_un_stem_ne_se_dit_jamais_par_le_seul_glyphe() {
        let en_mots =
            |texte: &str, nom: &str, italique: bool| (texte.to_string(), nom.to_string(), italique);
        assert_eq!(
            type_en_mots(&TypeVu::Propose(TypeDeStem::Voix)),
            en_mots("~ voix", "voix, en attente", true)
        );
        assert_eq!(
            type_en_mots(&TypeVu::Garde(TypeDeStem::Voix)),
            en_mots("⇣ voix", "voix, venu d'un fichier", false)
        );
        assert_eq!(
            type_en_mots(&TypeVu::Choisi(TypeDeStem::Voix)),
            en_mots("voix", "voix", false)
        );
        // `Choeurs` s'écrit « chœurs ».
        assert_eq!(
            type_en_mots(&TypeVu::Propose(TypeDeStem::Choeurs)),
            en_mots("~ chœurs", "chœurs, en attente", true)
        );
        assert_eq!(
            type_en_mots(&TypeVu::Garde(TypeDeStem::Choeurs)),
            en_mots("⇣ chœurs", "chœurs, venu d'un fichier", false)
        );
        // Le nom accessible ne porte aucun glyphe.
        for type_de_stem in TYPES_DE_STEM {
            for type_vu in [
                TypeVu::Propose(type_de_stem.clone()),
                TypeVu::Garde(type_de_stem.clone()),
                TypeVu::Choisi(type_de_stem),
            ] {
                let (_, nom, _) = type_en_mots(&type_vu);
                assert!(!nom.contains('~') && !nom.contains('⇣'), "{nom}");
            }
        }
    }

    #[test]
    fn un_texte_verse_piege_se_montre_tel_quel() {
        let piege = "<script>alert(1)</script> &amp;";
        assert_eq!(
            texte_a_montrer(&TexteLu {
                texte: Some(piege.to_string())
            }),
            piege
        );
        assert_eq!(
            texte_a_montrer(&TexteLu { texte: None }),
            "Ce texte versé est illisible."
        );
    }

    #[test]
    fn les_douze_types_de_stem_se_disent_et_se_choisissent() {
        let tous = [
            TypeDeStem::Voix,
            TypeDeStem::Choeurs,
            TypeDeStem::Batterie,
            TypeDeStem::Percussions,
            TypeDeStem::Basse,
            TypeDeStem::Guitare,
            TypeDeStem::Clavier,
            TypeDeStem::Cordes,
            TypeDeStem::Cuivres,
            TypeDeStem::Synthe,
            TypeDeStem::Effets,
            TypeDeStem::Autre,
        ];
        // La liste « Choisir le type » les offre tous les douze, dans cet ordre.
        assert_eq!(TYPES_DE_STEM, tous);
        let libelles: Vec<&str> = tous.iter().cloned().map(libelle_du_type).collect();
        assert_eq!(
            libelles,
            [
                "voix",
                "chœurs",
                "batterie",
                "percussions",
                "basse",
                "guitare",
                "clavier",
                "cordes",
                "cuivres",
                "synthé",
                "effets",
                "autre",
            ]
        );
        // Les libellés que le noyau écrit, dans le même ordre.
        let du_noyau: Vec<&str> = noyau::donnees::stems::TypeDeStem::TOUS
            .into_iter()
            .map(|type_de_stem| type_de_stem.libelle())
            .collect();
        assert_eq!(libelles, du_noyau);
        // Chaque libellé rend le type de départ.
        for type_de_stem in tous {
            assert_eq!(
                type_du_libelle(libelle_du_type(type_de_stem.clone())),
                Some(type_de_stem)
            );
        }
        // Une valeur stockée n'est pas un libellé, ni un texte vide ou d'une autre casse.
        for autre in ["choeurs", "synthe", "", "Voix", "piste"] {
            assert_eq!(type_du_libelle(autre), None, "{autre:?}");
        }
    }

    #[test]
    fn l_adresse_d_une_captation() {
        assert_eq!(
            adresse(EMPREINTE),
            "http://captation.localhost/\
             3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a"
        );
        assert_eq!(adresse(STEM), format!("http://captation.localhost/{STEM}"));
    }

    #[test]
    fn le_titre_d_une_captation_dit_sa_sorte_et_son_format() {
        let titre = |sorte: Sorte, faits: FaitsDUneCaptation| {
            titre_de_la_captation(&captation(sorte, faits, &[], OrigineDeclaree::Aucune))
        };
        assert_eq!(titre(Sorte::Prise, wav()), "Prise · wav");
        assert_eq!(
            titre(Sorte::MidiVerseSeul, format("smf1")),
            "MIDI versé · smf1"
        );
        assert_eq!(
            titre(Sorte::TexteVerse, format("chordpro")),
            "Texte versé · chordpro"
        );
        assert_eq!(titre(Sorte::Prise, sans_fait()), "Prise · —");
        // Une prise en stems : le nombre de ses stems, au singulier jusqu'à un.
        let mut jeu = captation(
            Sorte::Prise,
            sans_fait(),
            &["Jeu A"],
            OrigineDeclaree::Aucune,
        );
        jeu.stems = vec![voix(); 10];
        assert_eq!(titre_de_la_captation(&jeu), "Prise en stems · 10 stems");
        jeu.stems = vec![voix()];
        assert_eq!(titre_de_la_captation(&jeu), "Prise en stems · 1 stem");
    }

    #[test]
    fn une_prise_en_stems_ne_s_ecoute_qu_en_ses_stems() {
        // La prise en stems : ses noms, son origine et sa durée, sans adresse ni constat.
        let mut jeu = captation(
            Sorte::Prise,
            FaitsDUneCaptation {
                duree_ms: Some(3_000),
                ..sans_fait()
            },
            &["Jeu A"],
            OrigineDeclaree::Aucune,
        );
        jeu.stems = vec![voix()];
        let montree = captation_montree(&jeu, None);
        assert_eq!(
            montree.lignes,
            textes(&[
                "Nom d'origine : Jeu A",
                "Autres noms : —",
                "Origine : —",
                "Durée : 0:03"
            ])
        );
        assert_eq!((montree.ecoute, montree.constat), (None, None));
        // Chaque stem : ses noms, son format et sa durée, son adresse, ou le constat.
        let voix = voix();
        assert_eq!(titre_du_stem(&voix), "Stem · wav");
        assert_eq!(type_a_demander(&voix.faits), Some("audio/wav"));
        let lisible = stem_montre(&voix, Some("probably"));
        assert_eq!(
            lisible,
            CaptationMontree {
                lignes: textes(&[
                    "Nom d'origine : Jeu A/voix.wav",
                    "Autres noms : —",
                    "Format : wav",
                    "Durée : 0:03",
                ]),
                ecoute: Some(format!("http://captation.localhost/{STEM}")),
                constat: None,
            }
        );
        let muet = stem_montre(&voix, Some(""));
        assert_eq!(muet.lignes, lisible.lignes);
        assert_eq!(
            (muet.ecoute, muet.constat),
            (None, Some(LECTURE_IMPOSSIBLE))
        );
        assert_eq!(apres_une_erreur(lisible).constat, Some(LECTURE_IMPOSSIBLE));
        // Son MIDI : ses noms, son format et sa division.
        let midi = voix.midi.as_ref().expect("le stem a son MIDI");
        assert_eq!(
            lignes_du_midi(midi),
            textes(&[
                "Nom d'origine : Jeu A/voix.mid",
                "Autres noms : —",
                "Format : smf1",
                "Division : 480",
            ])
        );
        let sans_midi = MidiVu {
            empreinte: MIDI.to_string(),
            faits: sans_fait(),
            noms: Vec::new(),
        };
        assert_eq!(
            lignes_du_midi(&sans_midi)[2..],
            ["Format : —".to_string(), "Division : —".to_string()]
        );
    }

    #[test]
    fn l_ecoute_se_nomme_par_le_premier_nom_vu() {
        assert_eq!(
            nom_de_l_ecoute(&textes(&["Démo 1.wav", "Copies/Démo 1.wav"]), "cette prise"),
            "Écouter « Démo 1.wav »"
        );
        assert_eq!(
            nom_de_l_ecoute(&voix().noms, "ce stem"),
            "Écouter « Jeu A/voix.wav »"
        );
        // Sans nom, ni identifiant ni empreinte : « cette prise », « ce stem » (question 26).
        assert_eq!(nom_de_l_ecoute(&[], "cette prise"), "Écouter cette prise");
        assert_eq!(nom_de_l_ecoute(&[], "ce stem"), "Écouter ce stem");
    }

    #[test]
    fn une_captation_garde_sa_cle_quand_son_idee_se_relit() {
        // Une prise sans origine, puis la même, relue après « Déclarer cette origine » : sa clé est
        // son empreinte, la même d'une lecture de l'idée à l'autre. Le volet garde sa ligne
        // montée, son écoute, et le focus qu'elle porte.
        let avant = captation(
            Sorte::Prise,
            wav(),
            &["Démo 1.wav"],
            OrigineDeclaree::Aucune,
        );
        let apres = CaptationVue {
            origine: OrigineDeclaree::Main,
            ..avant.clone()
        };
        assert_eq!(cle_d_une_captation(&avant), EMPREINTE);
        assert_eq!(cle_d_une_captation(&apres), cle_d_une_captation(&avant));
        // Une autre captation de l'idée a une autre clé.
        let mut paroles = captation(
            Sorte::TexteVerse,
            format("chordpro"),
            &["Paroles/Pont.cho"],
            OrigineDeclaree::Aucune,
        );
        paroles.captation.empreinte = AUTRE.to_string();
        assert_ne!(cle_d_une_captation(&paroles), cle_d_une_captation(&avant));
        // La ligne relit sa captation par sa clé : la vue d'après, son origine comprise ; aucune,
        // si l'idée relue ne la porte plus.
        let relues = [paroles.clone(), apres.clone()];
        assert_eq!(captation_relue(&relues, EMPREINTE), Some(apres));
        assert_eq!(captation_relue(&[paroles], EMPREINTE), None);
    }

    #[test]
    fn un_stem_garde_sa_cle_quand_son_type_change() {
        // « Garder », puis « Choisir ce type » : le type change, la clé du stem reste son
        // empreinte.
        let propose = voix();
        let garde = StemVu {
            type_de_stem: TypeVu::Garde(TypeDeStem::Voix),
            ..voix()
        };
        let choisi = StemVu {
            type_de_stem: TypeVu::Choisi(TypeDeStem::Choeurs),
            ..voix()
        };
        assert_eq!(cle_d_un_stem(&propose), STEM);
        assert_eq!(cle_d_un_stem(&garde), STEM);
        assert_eq!(cle_d_un_stem(&choisi), STEM);
        // Un autre stem de la prise a une autre clé.
        let basse = StemVu {
            empreinte: AUTRE.to_string(),
            noms: textes(&["Jeu A/basse.wav"]),
            midi: None,
            ..voix()
        };
        assert_ne!(cle_d_un_stem(&basse), cle_d_un_stem(&propose));
        // Le stem se relit par sa clé : son type d'après ; aucun, s'il n'est plus dans la prise.
        let relus = [basse.clone(), choisi.clone()];
        assert_eq!(stem_relu(&relus, STEM), Some(choisi));
        assert_eq!(stem_relu(&[basse], STEM), None);
    }
}
