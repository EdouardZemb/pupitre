//! L'import d'un dossier à l'écran (CAP-03) : ce que l'écran en décide sans rien demander à
//! l'établi. La conduite d'un import ouvert, unité par unité, chaque réponse attendue avant la
//! suivante (question 1) ; la relecture de la boîte qu'appelle la réponse d'une unité, à la fin
//! seulement (point de revue 6), ou l'arrêt d'une conduite qui a versé sans clore ; les
//! déclarations que l'écran envoie (balayage Q2) ; et ce que disent un dossier inspecté, une
//! déclaration reprise, la place et le rapport, sans identifiant ni empreinte.

use commandes::{
    Compte, Declaration, DeclarationDUnDossier, DossierInspecte, FichierInspecte, ImportOuvert,
    NatureDuFichier, OrigineADeclarer, RapportDImport, Refus,
};
use noyau::donnees::rapport::go;

/// Le texte du volet quand un import est resté ouvert, que ce dossier ne reprend pas, le même
/// dossier rechoisi compris (question 35 ; V12).
pub(crate) const IMPORT_OUVERT_AILLEURS: &str = "Un import est resté ouvert, que ce dossier ne \
                                                 reprend pas : verser celui-ci le clôt, avec ce \
                                                 qu'il a versé.";

/// Le texte du volet quand l'inspection reprend un import resté ouvert (question 2) ; ses
/// déclarations suivent, sans choix (R2).
pub(crate) const IMPORT_REPRIS: &str =
    "Cet import reprend celui resté ouvert : les fichiers déjà versés ne se relisent pas.";

/// Le constat du volet quand la conduite s'arrête avant la clôture, par « Arrêter » ou sur un
/// refus, que le bandeau dit : l'import reste ouvert (question 2). « Verser » ne s'offrant plus,
/// il dit comment le finir, par la règle de l'avertissement de l'état du fonds
/// (`IMPORT_RESTE_OUVERT`, aux services).
pub(crate) const IMPORT_ARRETE: &str = "L'import s'est arrêté ; il reste ouvert : rechoisir son \
                                        dossier le reprend, s'il a déjà versé un fichier sous \
                                        son nom ; sinon, le prochain import le clôt.";

/// Le refus d'un nom de générateur vide, une fois ses blancs ôtés : le texte du noyau
/// (`gestes::Impossible::NomDeGenerateurVide`), dit avant l'envoi.
const GENERATEUR_SANS_NOM: &str = "Le nom du générateur est vide.";

/// La proposition d'un jeu de stems, que l'inspection fait d'un dossier dont au moins deux WAV ont
/// la même durée (CAP-03 · 8) : en attente, jamais appliquée d'office.
const JEU_PROPOSE: &str = "~ jeu de stems proposé, en attente";

/// L'unité suivante d'un import (question 1) : chaque fichier hors des jeux, dans l'ordre des
/// rangs ; puis, pour chaque jeu, ses fichiers, puis sa prise en stems ; puis la clôture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unite {
    /// Verser le fichier de ce rang (`verser_un_fichier`).
    Fichier(u64),
    /// Verser la prise en stems du jeu de ce dossier (`verser_une_prise_en_stems`).
    PriseEnStems(String),
    /// Clore l'import (`clore_l_import`).
    Clore,
}

/// La conduite d'un import ouvert : ce qui reste, ce qui est fait.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Conduite {
    /// Les unités, dans l'ordre où elles se demandent, la clôture en dernier.
    unites: Vec<Unite>,
    /// Le rang, dans `unites`, de l'unité à demander.
    rang: usize,
    /// Les fichiers à verser, ceux des jeux compris.
    fichiers: u64,
    /// Les fichiers dont la réponse est venue, acceptée.
    faits: u64,
    /// La conduite s'est arrêtée : sur un refus, ou par « Arrêter ».
    arretee: bool,
}

impl Conduite {
    /// La conduite de l'import `ouvert` : ses rangs hors des jeux, rangés ; puis chacun de ses
    /// jeux, dans l'ordre où il les rend, ses rangs puis sa prise en stems ; puis la clôture.
    pub(crate) fn de(ouvert: &ImportOuvert) -> Self {
        let mut rangs = ouvert.rangs.clone();
        rangs.sort_unstable();
        let mut unites: Vec<Unite> = rangs.into_iter().map(Unite::Fichier).collect();
        for jeu in &ouvert.jeux {
            unites.extend(jeu.rangs.iter().copied().map(Unite::Fichier));
            unites.push(Unite::PriseEnStems(jeu.dossier.clone()));
        }
        unites.push(Unite::Clore);
        let fichiers = unites
            .iter()
            .filter(|unite| matches!(unite, Unite::Fichier(_)))
            .count() as u64;
        Conduite {
            unites,
            rang: 0,
            fichiers,
            faits: 0,
            arretee: false,
        }
    }

    /// L'unité à demander ; `None` après la clôture, après un refus, ou l'import arrêté.
    pub(crate) fn suivante(&self) -> Option<Unite> {
        if self.arretee {
            return None;
        }
        self.unites.get(self.rang).cloned()
    }

    /// Note la réponse à `unite` : faite, elle passe à la suivante, et un fichier compte parmi les
    /// faits ; refusée, la conduite s'arrête. La réponse faite d'une autre unité que celle à
    /// demander ne fait rien passer.
    pub(crate) fn noter(&mut self, unite: &Unite, faite: bool) {
        if !faite {
            self.arretee = true;
            return;
        }
        if self.unites.get(self.rang) == Some(unite) {
            self.rang += 1;
            if matches!(unite, Unite::Fichier(_)) {
                self.faits += 1;
            }
        }
    }

    /// « Arrêter » : la conduite s'arrête entre deux unités ; l'import reste ouvert (question 2).
    /// La réponse de l'unité déjà demandée se note encore (`noter`).
    pub(crate) fn arreter(&mut self) {
        self.arretee = true;
    }

    /// Vrai si la conduite, arrêtée sans clôture, par « Arrêter » ou sur un refus, après au moins
    /// une unité acceptée, demande de relire la boîte et l'état du fonds, une fois : chaque
    /// fichier versé a fait naître son idée, que la boîte montre dès l'arrêt, sans attendre une
    /// clôture qui ne vient pas. Non en route, où seule la clôture relit (`relire_apres`), non sans
    /// unité acceptée, et non après une clôture acceptée, que `relire_apres` relit déjà : une
    /// conduite ne relit jamais deux fois.
    pub(crate) fn relire_a_l_arret(&self) -> bool {
        self.arretee && self.rang > 0 && self.rang < self.unites.len()
    }

    /// « 12 fichiers versés sur 80 », d'après les réponses ; dit toutes les dix unités et à la fin,
    /// le dernier fichier répondu ou la conduite arrêtée ; rien entre deux. Au singulier jusqu'à
    /// un, les nombres groupés (`groupe`).
    pub(crate) fn avancee(&self) -> Option<String> {
        let palier =
            self.faits > 0 && (self.faits.is_multiple_of(10) || self.faits == self.fichiers);
        (palier || self.arretee).then(|| {
            format!(
                "{} sur {}",
                nombre(self.faits, "fichier versé", "fichiers versés"),
                groupe(self.fichiers)
            )
        })
    }
}

/// Vrai si la réponse à `unite` demande de relire la boîte (point de revue 6 ; balayage Q1) : seule
/// la réponse de `Unite::Clore`, acceptée, le demande ; un `Fichier` ou une `PriseEnStems`,
/// acceptés, une clôture refusée et une unité refusée, non. La décision est pure :
/// `Ecran::apres_une_unite` ne relit que sur ce oui.
pub(crate) fn relire_apres(unite: &Unite, issue: &Result<Option<String>, Refus>) -> bool {
    *unite == Unite::Clore && issue.is_ok()
}

/// Le choix de l'écran pour un dossier inspecté : les deux familles de `commandes::Declaration`
/// (`{ stems, origine }` ; balayage Q2), le jeu de stems et l'origine. Sans choix : ni jeu, ni
/// origine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ChoixDuDossier {
    /// Le dossier se déclare jeu de stems.
    pub(crate) stems: bool,
    /// L'origine choisie.
    pub(crate) origine: ChoixDOrigine,
}

/// L'origine choisie d'un dossier : aucune, de la main de Sacha, ou générée par le générateur
/// nommé, son nom tel qu'il est tapé.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum ChoixDOrigine {
    #[default]
    Aucune,
    Main,
    Generee(String),
}

/// L'origine à déclarer que dit le choix `origine`, à l'import comme après lui : un nom de
/// générateur part sans ses blancs de tête et de fin (`str::trim`), et « Atelier inventé  » ne fait
/// pas un second générateur ; vide une fois ses blancs ôtés, il se refuse avant l'envoi, « Le nom
/// du générateur est vide. », comme le noyau (`gestes.rs:200`, `:260`) ; le reste part tel qu'il
/// est tapé, un caractère de contrôle compris, que les services refusent, et leur refus va au
/// bandeau.
pub(crate) fn origine_a_declarer(
    origine: &ChoixDOrigine,
) -> Result<OrigineADeclarer, &'static str> {
    match origine {
        ChoixDOrigine::Aucune => Ok(OrigineADeclarer::Aucune),
        ChoixDOrigine::Main => Ok(OrigineADeclarer::Main),
        ChoixDOrigine::Generee(tape) => {
            let nom = tape.trim();
            if nom.is_empty() {
                Err(GENERATEUR_SANS_NOM)
            } else {
                Ok(OrigineADeclarer::Generee {
                    nom: nom.to_string(),
                })
            }
        }
    }
}

/// Les déclarations à envoyer : chaque choix avec un jeu ou une origine, un choix sans l'un ni
/// l'autre est omis ; un nom de générateur part sans ses blancs de tête et de fin, et, vide une
/// fois ses blancs ôtés, refuse avant l'envoi, « Le nom du générateur est vide. », comme le noyau
/// (`gestes.rs:200`, `:260`) ; le reste part tel qu'il est tapé, un caractère de contrôle compris,
/// et le refus des services va au bandeau (`origine_a_declarer`).
pub(crate) fn declarations_choisies(
    choix: &[(String, ChoixDuDossier)],
) -> Result<Vec<DeclarationDUnDossier>, &'static str> {
    let mut declarations = Vec::new();
    for (chemin, choix) in choix {
        let origine = origine_a_declarer(&choix.origine)?;
        if choix.stems || origine != OrigineADeclarer::Aucune {
            declarations.push(DeclarationDUnDossier {
                chemin: chemin.clone(),
                declaration: Declaration {
                    stems: choix.stems,
                    origine,
                },
            });
        }
    }
    Ok(declarations)
}

/// Le choix que pose « Reprendre cette déclaration » pour le dossier `dossier` : sa déclaration
/// reproposée, le jeu de stems compris s'il a un fichier audio, puisque sa case n'est offerte
/// qu'alors ; `None` sans déclaration reproposée. Elle ne s'applique jamais seule.
pub(crate) fn choix_repris(dossier: &DossierInspecte) -> Option<ChoixDuDossier> {
    dossier
        .reproposee
        .as_ref()
        .map(|reproposee| ChoixDuDossier {
            stems: reproposee.stems && dossier.audio > 0,
            origine: match &reproposee.origine {
                OrigineADeclarer::Aucune => ChoixDOrigine::Aucune,
                OrigineADeclarer::Main => ChoixDOrigine::Main,
                OrigineADeclarer::Generee { nom } => ChoixDOrigine::Generee(nom.clone()),
            },
        })
}

/// Le nom d'un dossier inspecté à l'écran : son chemin, ou « Le dossier versé » pour `""`.
pub(crate) fn nom_du_dossier(chemin: &str) -> &str {
    if chemin.is_empty() {
        "Le dossier versé"
    } else {
        chemin
    }
}

/// Ce que dit une déclaration, par ses deux parts, le jeu de stems puis l'origine : « Jeu de
/// stems », « De la main de Sacha », « Générée par <nom> », ou, avec le jeu, « Jeu de stems, de la
/// main de Sacha », « Jeu de stems, générée par <nom> » ; « Aucune origine » sans l'un ni l'autre.
fn parts_de_la_declaration(declaration: &Declaration) -> String {
    let (seule, apres_le_jeu) = match &declaration.origine {
        OrigineADeclarer::Aucune if declaration.stems => return "Jeu de stems".to_string(),
        OrigineADeclarer::Aucune => return "Aucune origine".to_string(),
        OrigineADeclarer::Main => (
            "De la main de Sacha".to_string(),
            "de la main de Sacha".to_string(),
        ),
        OrigineADeclarer::Generee { nom } => {
            (format!("Générée par {nom}"), format!("générée par {nom}"))
        }
    };
    if declaration.stems {
        format!("Jeu de stems, {apres_le_jeu}")
    } else {
        seule
    }
}

/// Ce que dit un dossier inspecté : son chemin (« Le dossier versé » pour `""`), ses fichiers
/// audio, et, en attente, « ~ jeu de stems proposé », ou la déclaration de l'import précédent,
/// reproposée, qui porte une `Declaration` entière et se dit de même, par ses deux parts : « ~ …,
/// déclaré à l'import précédent, en attente ». Les deux, quand l'inspection fait les deux.
pub(crate) fn lignes_d_un_dossier(dossier: &DossierInspecte) -> Vec<String> {
    let mut lignes = vec![
        nom_du_dossier(&dossier.chemin).to_string(),
        nombre(dossier.audio, "fichier audio", "fichiers audio"),
    ];
    if dossier.jeu_propose {
        lignes.push(JEU_PROPOSE.to_string());
    }
    if let Some(reproposee) = &dossier.reproposee {
        lignes.push(format!(
            "~ {}, déclaré à l'import précédent, en attente",
            parts_de_la_declaration(reproposee)
        ));
    }
    lignes
}

/// Ce que dit une déclaration reprise, sans choix (R2), par ses deux parts (balayage Q2) : « Jeu de
/// stems, déclaré à l'ouverture de cet import », « De la main de Sacha, … », « Générée par <nom>,
/// … », et, pour un dossier qui porte les deux, « Jeu de stems, générée par <nom>, déclaré à
/// l'ouverture de cet import ». Le chemin du dossier se dit à part (`nom_du_dossier`).
pub(crate) fn ligne_d_une_declaration_reprise(declaration: &DeclarationDUnDossier) -> String {
    format!(
        "{}, déclaré à l'ouverture de cet import",
        parts_de_la_declaration(&declaration.declaration)
    )
}

/// Les fichiers d'un dossier inspecté, par nature : « 80 fichiers : 77 audio, 2 MIDI, 1 texte,
/// 0 ignoré », au singulier jusqu'à un, les nombres groupés (`groupe`).
pub(crate) fn fichiers_par_nature(fichiers: &[FichierInspecte]) -> String {
    let compter = |nature: fn(&NatureDuFichier) -> bool| {
        fichiers
            .iter()
            .filter(|fichier| nature(&fichier.nature))
            .count() as u64
    };
    let audio = compter(|nature| matches!(nature, NatureDuFichier::Audio { .. }));
    let midi = compter(|nature| matches!(nature, NatureDuFichier::Midi));
    let textes = compter(|nature| matches!(nature, NatureDuFichier::Texte { .. }));
    let ignores = compter(|nature| matches!(nature, NatureDuFichier::Ignore));
    format!(
        "{} : {} audio, {} MIDI, {}, {}",
        nombre(fichiers.len() as u64, "fichier", "fichiers"),
        groupe(audio),
        groupe(midi),
        nombre(textes, "texte", "textes"),
        nombre(ignores, "ignoré", "ignorés")
    )
}

/// « À verser : 0,1 Go ; place libre : 12,3 Go » : la taille à verser arrondie au dixième
/// supérieur, la place libre au dixième inférieur, comme le manque (`rapport::go`).
pub(crate) fn place_a_verser(a_verser: u64, libre: u64) -> String {
    format!(
        "À verser : {} ; place libre : {}",
        go(a_verser, true),
        go(libre, false)
    )
}

/// Le rapport en lignes, les nombres groupés par trois chiffres, une espace insécable (U+00A0)
/// entre deux groupes : « Vus : 80 fichiers, 83 009 octets », « Versés : … », « Dédoublonnés :
/// … », « Illisibles, parmi les versés : … », « Ignorés : … », « Sans nom, parmi les versés : …
/// (les fichiers n° 4 et 9) », « Origines changées : 2 » (le champ `origines_changees`, et CAP-03 :
/// « le rapport dit chaque origine qu'un import change » ; balayage Q14). Ni l'identifiant de
/// l'import, ni une empreinte.
pub(crate) fn lignes_du_rapport(rapport: &RapportDImport) -> Vec<String> {
    let compte = |compte: &Compte| {
        format!(
            "{}, {}",
            nombre(compte.fichiers, "fichier", "fichiers"),
            nombre(compte.octets, "octet", "octets")
        )
    };
    vec![
        format!("Vus : {}", compte(&rapport.vus)),
        format!("Versés : {}", compte(&rapport.verses)),
        format!("Dédoublonnés : {}", compte(&rapport.dedoublonnes)),
        format!(
            "Illisibles, parmi les versés : {}",
            compte(&rapport.illisibles)
        ),
        format!("Ignorés : {}", compte(&rapport.ignores)),
        format!(
            "Sans nom, parmi les versés : {}{}",
            compte(&rapport.sans_nom),
            rangs_des_sans_nom(&rapport.fichiers_sans_nom)
        ),
        format!("Origines changées : {}", groupe(rapport.origines_changees)),
    ]
}

/// « (le fichier n° 4) », « (les fichiers n° 4 et 9) », « (les fichiers n° 4, 7 et 9) », précédé
/// d'une espace : les rangs des fichiers sans nom, chacun écrit comme les messages des services
/// nomment un fichier par son rang, sans groupe ; rien sans rang.
fn rangs_des_sans_nom(rangs: &[u64]) -> String {
    match rangs {
        [] => String::new(),
        [rang] => format!(" (le fichier n° {rang})"),
        [debut @ .., dernier] => {
            let debut: Vec<String> = debut.iter().map(u64::to_string).collect();
            format!(" (les fichiers n° {} et {dernier})", debut.join(", "))
        }
    }
}

/// `n` (`groupe`), suivi du mot qui le compte, au singulier jusqu'à un : « 0 fichier »,
/// « 2 fichiers ».
pub(crate) fn nombre(n: u64, singulier: &str, pluriel: &str) -> String {
    let mot = if n <= 1 { singulier } else { pluriel };
    format!("{} {mot}", groupe(n))
}

/// `n` en chiffres, groupés par trois depuis la droite, une espace insécable (U+00A0) entre deux
/// groupes : « 83 009 » ; une seule règle pour tout nombre groupé à l'écran (balayage Q13).
pub(crate) fn groupe(n: u64) -> String {
    let chiffres = n.to_string();
    let mut groupes = String::new();
    for (rang, chiffre) in chiffres.chars().enumerate() {
        if rang > 0 && (chiffres.len() - rang).is_multiple_of(3) {
            groupes.push('\u{a0}');
        }
        groupes.push(chiffre);
    }
    groupes
}

#[cfg(test)]
mod tests {
    use super::*;
    use commandes::{
        Compte, Declaration, DeclarationDUnDossier, DossierInspecte, FichierInspecte, ImportOuvert,
        JeuAVerser, NatureDuFichier, OrigineADeclarer, Raison, RapportDImport, Refus,
    };

    /// Un jeu à verser inventé : son dossier et les rangs de ses fichiers.
    fn jeu(dossier: &str, rangs: &[u64]) -> JeuAVerser {
        JeuAVerser {
            dossier: dossier.to_string(),
            rangs: rangs.to_vec(),
        }
    }

    /// Un import ouvert inventé : ses rangs hors des jeux, et ses jeux.
    fn ouvert(rangs: &[u64], jeux: Vec<JeuAVerser>) -> ImportOuvert {
        ImportOuvert {
            import: "import-invente".to_string(),
            repris: false,
            rangs: rangs.to_vec(),
            jeux,
            avertissement: None,
        }
    }

    /// Les unités que demande `conduite`, chacune acceptée, jusqu'à ce qu'elle n'en demande plus.
    fn menee_de_bout_en_bout(conduite: &mut Conduite) -> Vec<Unite> {
        let mut demandees = Vec::new();
        while let Some(unite) = conduite.suivante() {
            conduite.noter(&unite, true);
            demandees.push(unite);
        }
        demandees
    }

    fn refus() -> Refus {
        Refus {
            raison: Raison::Impossible,
            message: "Un refus inventé.".to_string(),
        }
    }

    fn generee(nom: &str) -> OrigineADeclarer {
        OrigineADeclarer::Generee {
            nom: nom.to_string(),
        }
    }

    fn choix(stems: bool, origine: ChoixDOrigine) -> ChoixDuDossier {
        ChoixDuDossier { stems, origine }
    }

    fn declaration(chemin: &str, stems: bool, origine: OrigineADeclarer) -> DeclarationDUnDossier {
        DeclarationDUnDossier {
            chemin: chemin.to_string(),
            declaration: Declaration { stems, origine },
        }
    }

    fn dossier(
        chemin: &str,
        audio: u64,
        jeu_propose: bool,
        reproposee: Option<Declaration>,
    ) -> DossierInspecte {
        DossierInspecte {
            chemin: chemin.to_string(),
            audio,
            jeu_propose,
            reproposee,
        }
    }

    fn compte(fichiers: u64, octets: u64) -> Compte {
        Compte { fichiers, octets }
    }

    fn fichier(rang: u64, nature: NatureDuFichier) -> FichierInspecte {
        FichierInspecte {
            rang,
            chemin: Some(format!("Démos/fichier {rang}")),
            octets: 1_000,
            nature,
            connu: false,
        }
    }

    #[test]
    fn la_conduite_verse_les_fichiers_puis_chaque_jeu_puis_clot() {
        let ouvert = ouvert(&[1, 4], vec![jeu("Jeu A", &[2, 3]), jeu("Jeu B", &[5])]);
        let mut conduite = Conduite::de(&ouvert);
        assert_eq!(
            menee_de_bout_en_bout(&mut conduite),
            vec![
                Unite::Fichier(1),
                Unite::Fichier(4),
                Unite::Fichier(2),
                Unite::Fichier(3),
                Unite::PriseEnStems("Jeu A".to_string()),
                Unite::Fichier(5),
                Unite::PriseEnStems("Jeu B".to_string()),
                Unite::Clore,
            ]
        );
        // La clôture répondue, plus rien ne se demande.
        assert_eq!(conduite.suivante(), None);
    }

    #[test]
    fn un_refus_arrete_la_conduite() {
        let mut conduite = Conduite::de(&ouvert(&[1, 2, 3], vec![jeu("Jeu A", &[4])]));
        let mut demandees = Vec::new();
        for faite in [true, false] {
            let unite = conduite.suivante().expect("une unité à demander");
            conduite.noter(&unite, faite);
            demandees.push(unite);
        }
        // Le fichier 2 refusé : rien ne se demande plus, pas même la clôture.
        assert_eq!(demandees, vec![Unite::Fichier(1), Unite::Fichier(2)]);
        assert_eq!(conduite.suivante(), None);
        assert!(menee_de_bout_en_bout(&mut conduite).is_empty());
    }

    #[test]
    fn arreter_laisse_l_import_ouvert() {
        let mut conduite = Conduite::de(&ouvert(&[1, 2], vec![]));
        let unite = conduite.suivante().expect("une unité à demander");
        assert_eq!(unite, Unite::Fichier(1));
        // « Arrêter » pendant que le fichier 1 se verse : sa réponse se note, puis rien ne se
        // demande plus, pas même la clôture ; l'import reste ouvert.
        conduite.arreter();
        conduite.noter(&unite, true);
        assert_eq!(conduite.suivante(), None);
        assert!(menee_de_bout_en_bout(&mut conduite).is_empty());
        // Le volet le dit, et dit comment finir l'import, « Verser » ne s'offrant plus : la règle
        // de l'avertissement que l'état du fonds pousse (`IMPORT_RESTE_OUVERT`, aux services).
        assert_eq!(
            IMPORT_ARRETE,
            "L'import s'est arrêté ; il reste ouvert : rechoisir son dossier le reprend, s'il a \
             déjà versé un fichier sous son nom ; sinon, le prochain import le clôt."
        );
    }

    #[test]
    fn l_avancee_se_dit_toutes_les_dix_unites_et_a_la_fin() {
        let rangs: Vec<u64> = (1..=25).collect();
        let mut conduite = Conduite::de(&ouvert(&rangs, vec![]));
        // Rien n'est encore répondu : rien ne se dit.
        assert_eq!(conduite.avancee(), None);
        for rang in 1..=25 {
            let unite = Unite::Fichier(rang);
            assert_eq!(conduite.suivante(), Some(unite.clone()));
            conduite.noter(&unite, true);
            let attendue = match rang {
                10 => Some("10 fichiers versés sur 25"),
                20 => Some("20 fichiers versés sur 25"),
                25 => Some("25 fichiers versés sur 25"),
                _ => None,
            };
            assert_eq!(
                conduite.avancee().as_deref(),
                attendue,
                "après le fichier {rang}"
            );
        }
        // Un seul fichier : au singulier.
        let mut seul = Conduite::de(&ouvert(&[7], vec![]));
        seul.noter(&Unite::Fichier(7), true);
        assert_eq!(seul.avancee().as_deref(), Some("1 fichier versé sur 1"));
        // Une conduite arrêtée dit où elle s'est arrêtée : c'est sa fin.
        let mut arretee = Conduite::de(&ouvert(&rangs, vec![]));
        for rang in 1..=3 {
            arretee.noter(&Unite::Fichier(rang), true);
        }
        assert_eq!(arretee.avancee(), None);
        arretee.noter(&Unite::Fichier(4), false);
        assert_eq!(
            arretee.avancee().as_deref(),
            Some("3 fichiers versés sur 25")
        );
        // Les nombres se groupent par trois chiffres, d'une espace insécable.
        let rangs: Vec<u64> = (1..=1_200).collect();
        let mut longue = Conduite::de(&ouvert(&rangs, vec![]));
        for rang in 1..=1_000 {
            longue.noter(&Unite::Fichier(rang), true);
        }
        assert_eq!(
            longue.avancee().as_deref(),
            Some("1\u{a0}000 fichiers versés sur 1\u{a0}200")
        );
    }

    #[test]
    fn les_declarations_choisies_et_un_generateur_sans_nom() {
        let choisis = [
            (
                "Brouillons".to_string(),
                choix(false, ChoixDOrigine::Aucune),
            ),
            ("Jeu A".to_string(), choix(true, ChoixDOrigine::Aucune)),
            ("Carnet".to_string(), choix(false, ChoixDOrigine::Main)),
            (
                "Atelier".to_string(),
                choix(false, ChoixDOrigine::Generee("Atelier inventé".to_string())),
            ),
            (
                "Jeu B".to_string(),
                choix(true, ChoixDOrigine::Generee("Atelier inventé".to_string())),
            ),
        ];
        // Un choix sans jeu et sans origine est omis ; les autres portent leurs deux parts.
        assert_eq!(
            declarations_choisies(&choisis),
            Ok(vec![
                declaration("Jeu A", true, OrigineADeclarer::Aucune),
                declaration("Carnet", false, OrigineADeclarer::Main),
                declaration("Atelier", false, generee("Atelier inventé")),
                declaration("Jeu B", true, generee("Atelier inventé")),
            ])
        );
        assert_eq!(declarations_choisies(&[]), Ok(Vec::new()));
        // Un nom de générateur vide, ou de blancs seuls : refusé avant l'envoi, comme le noyau.
        for nom in ["", " \t "] {
            let choisis = [
                ("Jeu A".to_string(), choix(true, ChoixDOrigine::Aucune)),
                (
                    "Atelier".to_string(),
                    choix(false, ChoixDOrigine::Generee(nom.to_string())),
                ),
            ];
            assert_eq!(
                declarations_choisies(&choisis),
                Err("Le nom du générateur est vide.")
            );
        }
        // Un nom qui porte un caractère de contrôle part tel quel : le refus des services ira au
        // bandeau.
        let illisible = "Atelier\u{7}inventé";
        let choisis = [(
            "Atelier".to_string(),
            choix(false, ChoixDOrigine::Generee(illisible.to_string())),
        )];
        assert_eq!(
            declarations_choisies(&choisis),
            Ok(vec![declaration("Atelier", false, generee(illisible))])
        );
    }

    #[test]
    fn un_nom_de_generateur_part_sans_ses_blancs_autour() {
        // « Atelier inventé » et « Atelier inventé  » : un seul générateur, puisque les blancs de
        // tête et de fin s'ôtent avant l'envoi, à l'import comme après lui.
        let generee_tapee = |nom: &str| ChoixDOrigine::Generee(nom.to_string());
        for tape in [
            "Atelier inventé  ",
            "  Atelier inventé",
            "\tAtelier inventé \u{a0}",
        ] {
            assert_eq!(
                origine_a_declarer(&generee_tapee(tape)),
                Ok(generee("Atelier inventé")),
                "« {tape} »"
            );
        }
        let choisis = [
            (
                "Atelier".to_string(),
                choix(false, generee_tapee("Atelier inventé  ")),
            ),
            (
                "Jeu B".to_string(),
                choix(true, generee_tapee(" Atelier inventé")),
            ),
        ];
        assert_eq!(
            declarations_choisies(&choisis),
            Ok(vec![
                declaration("Atelier", false, generee("Atelier inventé")),
                declaration("Jeu B", true, generee("Atelier inventé")),
            ])
        );
        // Les blancs du milieu restent, et un nom fait de blancs reste refusé.
        assert_eq!(
            origine_a_declarer(&generee_tapee(" Atelier  inventé ")),
            Ok(generee("Atelier  inventé"))
        );
        assert_eq!(
            origine_a_declarer(&generee_tapee(" \u{a0}\t")),
            Err("Le nom du générateur est vide.")
        );
    }

    #[test]
    fn cap03_8_un_dossier_dit_son_jeu_propose_en_attente() {
        // Trois WAV de même durée : l'inspection propose le jeu, que l'écran dit en attente, sans
        // jamais le déclarer.
        assert_eq!(
            lignes_d_un_dossier(&dossier("Démos", 3, true, None)),
            [
                "Démos",
                "3 fichiers audio",
                "~ jeu de stems proposé, en attente"
            ]
        );
        // Sans proposition, son chemin et ses fichiers audio ; le dossier versé se nomme ainsi.
        assert_eq!(
            lignes_d_un_dossier(&dossier("", 1, false, None)),
            ["Le dossier versé", "1 fichier audio"]
        );
        assert_eq!(
            lignes_d_un_dossier(&dossier("Textes", 0, false, None)),
            ["Textes", "0 fichier audio"]
        );
        // La déclaration d'un import précédent, reproposée, se dit par ses deux parts.
        let reproposee = |stems: bool, origine: OrigineADeclarer| {
            lignes_d_un_dossier(&dossier(
                "Jeu A",
                2,
                false,
                Some(Declaration { stems, origine }),
            ))
        };
        assert_eq!(
            reproposee(true, OrigineADeclarer::Aucune)[2],
            "~ Jeu de stems, déclaré à l'import précédent, en attente"
        );
        assert_eq!(
            reproposee(false, generee("Atelier inventé"))[2],
            "~ Générée par Atelier inventé, déclaré à l'import précédent, en attente"
        );
        assert_eq!(
            reproposee(true, generee("Atelier inventé"))[2],
            "~ Jeu de stems, générée par Atelier inventé, déclaré à l'import précédent, en attente"
        );
        assert_eq!(
            reproposee(false, OrigineADeclarer::Main)[2],
            "~ De la main de Sacha, déclaré à l'import précédent, en attente"
        );
        // Le jeu proposé et une déclaration reproposée : les deux en attente.
        let les_deux = Declaration {
            stems: true,
            origine: OrigineADeclarer::Main,
        };
        assert_eq!(
            lignes_d_un_dossier(&dossier("Jeu A", 2, true, Some(les_deux))),
            [
                "Jeu A",
                "2 fichiers audio",
                "~ jeu de stems proposé, en attente",
                "~ Jeu de stems, de la main de Sacha, déclaré à l'import précédent, en attente",
            ]
        );
    }

    #[test]
    fn reprendre_une_declaration_la_pose_sur_le_choix() {
        let reproposee = Declaration {
            stems: true,
            origine: generee("Atelier inventé"),
        };
        assert_eq!(
            choix_repris(&dossier("Jeu A", 2, false, Some(reproposee))),
            Some(choix(
                true,
                ChoixDOrigine::Generee("Atelier inventé".to_string())
            ))
        );
        // Sans fichier audio, le jeu ne se reprend pas : sa case n'est pas offerte, et les services
        // le refuseraient ; l'origine, si.
        let reproposee = Declaration {
            stems: true,
            origine: OrigineADeclarer::Main,
        };
        assert_eq!(
            choix_repris(&dossier("Textes", 0, false, Some(reproposee))),
            Some(choix(false, ChoixDOrigine::Main))
        );
        // Rien de reproposé : rien à reprendre ; un jeu proposé ne se reprend pas ainsi.
        assert_eq!(choix_repris(&dossier("Démos", 3, true, None)), None);
    }

    #[test]
    fn une_reprise_montre_ses_declarations_sans_choix() {
        assert_eq!(
            ligne_d_une_declaration_reprise(&declaration("Jeu A", true, OrigineADeclarer::Aucune)),
            "Jeu de stems, déclaré à l'ouverture de cet import"
        );
        assert_eq!(
            ligne_d_une_declaration_reprise(&declaration(
                "Atelier",
                false,
                generee("Atelier inventé")
            )),
            "Générée par Atelier inventé, déclaré à l'ouverture de cet import"
        );
        assert_eq!(
            ligne_d_une_declaration_reprise(&declaration(
                "Jeu B",
                true,
                generee("Atelier inventé")
            )),
            "Jeu de stems, générée par Atelier inventé, déclaré à l'ouverture de cet import"
        );
        assert_eq!(
            ligne_d_une_declaration_reprise(&declaration("Carnet", false, OrigineADeclarer::Main)),
            "De la main de Sacha, déclaré à l'ouverture de cet import"
        );
        assert_eq!(
            IMPORT_OUVERT_AILLEURS,
            "Un import est resté ouvert, que ce dossier ne reprend pas : verser celui-ci le clôt, \
             avec ce qu'il a versé."
        );
        assert_eq!(
            IMPORT_REPRIS,
            "Cet import reprend celui resté ouvert : les fichiers déjà versés ne se relisent pas."
        );
    }

    #[test]
    fn les_fichiers_se_comptent_par_nature() {
        let audio = || NatureDuFichier::Audio {
            format: "wav".to_string(),
        };
        let texte = || NatureDuFichier::Texte {
            format: "brut".to_string(),
        };
        let mut fichiers: Vec<_> = (0..77).map(|rang| fichier(rang, audio())).collect();
        fichiers.push(fichier(77, NatureDuFichier::Midi));
        fichiers.push(fichier(78, NatureDuFichier::Midi));
        fichiers.push(fichier(79, texte()));
        assert_eq!(
            fichiers_par_nature(&fichiers),
            "80 fichiers : 77 audio, 2 MIDI, 1 texte, 0 ignoré"
        );
        fichiers.push(fichier(80, texte()));
        fichiers.push(fichier(81, NatureDuFichier::Ignore));
        fichiers.push(fichier(82, NatureDuFichier::Ignore));
        assert_eq!(
            fichiers_par_nature(&fichiers),
            "83 fichiers : 77 audio, 2 MIDI, 2 textes, 2 ignorés"
        );
        assert_eq!(
            fichiers_par_nature(&[]),
            "0 fichier : 0 audio, 0 MIDI, 0 texte, 0 ignoré"
        );
    }

    #[test]
    fn la_place_se_dit_en_go() {
        // La taille à verser arrondie au dixième supérieur, la place libre au dixième inférieur,
        // comme le manque (`rapport::go`).
        assert_eq!(
            place_a_verser(83_009, 12_345_678_901),
            "À verser : 0,1 Go ; place libre : 12,3 Go"
        );
    }

    #[test]
    fn le_rapport_se_dit_en_lignes() {
        // Les comptes de CAP-03 · 1 (`les_comptes_de_cap03_1`, au noyau) : 80 fichiers vus, dont
        // 3 doublons de contenu ; et deux origines changées.
        let rapport = RapportDImport {
            import: "import-invente".to_string(),
            vus: compte(80, 83_009),
            verses: compte(77, 80_003),
            dedoublonnes: compte(3, 3_006),
            illisibles: compte(0, 0),
            ignores: compte(0, 0),
            sans_nom: compte(0, 0),
            origines_changees: 2,
            fichiers_sans_nom: Vec::new(),
        };
        let lignes = lignes_du_rapport(&rapport);
        assert_eq!(
            lignes,
            [
                "Vus : 80 fichiers, 83\u{a0}009 octets",
                "Versés : 77 fichiers, 80\u{a0}003 octets",
                "Dédoublonnés : 3 fichiers, 3\u{a0}006 octets",
                "Illisibles, parmi les versés : 0 fichier, 0 octet",
                "Ignorés : 0 fichier, 0 octet",
                "Sans nom, parmi les versés : 0 fichier, 0 octet",
                "Origines changées : 2",
            ]
        );
        // L'identifiant de l'import ne se montre pas.
        assert!(lignes.iter().all(|ligne| !ligne.contains("import-invente")));
        // Les fichiers sans nom se nomment par leur rang, comme les messages des services.
        let sans_nom = |fichiers: u64, octets: u64, rangs: &[u64]| {
            lignes_du_rapport(&RapportDImport {
                sans_nom: compte(fichiers, octets),
                fichiers_sans_nom: rangs.to_vec(),
                ..rapport.clone()
            })[5]
                .clone()
        };
        assert_eq!(
            sans_nom(1, 1_024, &[4]),
            "Sans nom, parmi les versés : 1 fichier, 1\u{a0}024 octets (le fichier n° 4)"
        );
        assert_eq!(
            sans_nom(2, 2_048, &[4, 9]),
            "Sans nom, parmi les versés : 2 fichiers, 2\u{a0}048 octets (les fichiers n° 4 et 9)"
        );
        assert_eq!(
            sans_nom(3, 3_072, &[4, 7, 1_009]),
            "Sans nom, parmi les versés : 3 fichiers, 3\u{a0}072 octets (les fichiers n° 4, 7 et \
             1009)"
        );
        // Un grand nombre se groupe par trois chiffres, d'une espace insécable.
        let gros = lignes_du_rapport(&RapportDImport {
            vus: compte(1_200, 1_234_567),
            origines_changees: 1_000,
            ..rapport
        });
        assert_eq!(
            gros[0],
            "Vus : 1\u{a0}200 fichiers, 1\u{a0}234\u{a0}567 octets"
        );
        assert_eq!(gros[6], "Origines changées : 1\u{a0}000");
    }

    #[test]
    fn l_import_ne_relit_la_boite_qu_a_la_fin() {
        // Le point de revue 6 : un import pendant une requête en cours ne relit la boîte qu'une
        // fois, à la réponse acceptée de la clôture, ou à l'arrêt d'une conduite qui a versé sans
        // clore ; la requête en cours, l'écran la garde. Le test garde la décision, pure : la
        // relecture elle-même demande l'établi.
        let avertissement = Ok(Some("Un avertissement inventé.".to_string()));
        for rang in 1..=3 {
            assert!(!relire_apres(&Unite::Fichier(rang), &Ok(None)));
        }
        assert!(!relire_apres(&Unite::Fichier(4), &avertissement));
        assert!(!relire_apres(
            &Unite::PriseEnStems("Jeu A".to_string()),
            &Ok(None)
        ));
        assert!(relire_apres(&Unite::Clore, &Ok(None)));
        assert!(relire_apres(&Unite::Clore, &avertissement));
        // Une clôture refusée, une unité refusée : rien ne se relit.
        assert!(!relire_apres(&Unite::Clore, &Err(refus())));
        assert!(!relire_apres(&Unite::Fichier(5), &Err(refus())));
        // Une conduite menée de bout en bout relit une fois, à la clôture.
        let mut conduite = Conduite::de(&ouvert(&[1, 2, 3], vec![jeu("Jeu A", &[4, 5])]));
        let relectures: Vec<Unite> = menee_de_bout_en_bout(&mut conduite)
            .into_iter()
            .filter(|unite| relire_apres(unite, &Ok(None)))
            .collect();
        assert_eq!(relectures, vec![Unite::Clore]);
        // Close, elle ne relit pas une seconde fois à l'arrêt.
        assert!(!conduite.relire_a_l_arret());

        // Arrêtée sans clôture, après au moins une unité acceptée, la conduite relit une fois, à
        // l'arrêt : chaque fichier versé a fait naître son idée.
        let rangs = [1, 2, 3, 4, 5];
        let mut arretee = Conduite::de(&ouvert(&rangs, vec![]));
        let mut relectures = 0;
        for rang in 1..=3 {
            let unite = Unite::Fichier(rang);
            assert_eq!(arretee.suivante(), Some(unite.clone()));
            arretee.noter(&unite, true);
            relectures += usize::from(relire_apres(&unite, &Ok(None)));
            // En route, rien ne se relit.
            assert!(!arretee.relire_a_l_arret());
        }
        arretee.arreter();
        relectures += usize::from(arretee.relire_a_l_arret());
        assert_eq!(relectures, 1);
        // « Arrêter » avant toute unité acceptée : rien à relire.
        let mut sans_unite = Conduite::de(&ouvert(&rangs, vec![]));
        sans_unite.arreter();
        assert!(!sans_unite.relire_a_l_arret());
        // Un fichier accepté, puis un fichier refusé : la conduite relit à l'arrêt.
        let mut refusee = Conduite::de(&ouvert(&rangs, vec![]));
        refusee.noter(&Unite::Fichier(1), true);
        refusee.noter(&Unite::Fichier(2), false);
        assert!(refusee.relire_a_l_arret());
        // Un refus dès la première unité : rien à relire.
        let mut refusee_d_emblee = Conduite::de(&ouvert(&rangs, vec![]));
        refusee_d_emblee.noter(&Unite::Fichier(1), false);
        assert!(!refusee_d_emblee.relire_a_l_arret());
        // « Arrêter » pendant la clôture, acceptée ensuite : `relire_apres` relit, l'arrêt non.
        let mut close = Conduite::de(&ouvert(&[1], vec![]));
        close.noter(&Unite::Fichier(1), true);
        assert_eq!(close.suivante(), Some(Unite::Clore));
        close.arreter();
        close.noter(&Unite::Clore, true);
        assert!(relire_apres(&Unite::Clore, &Ok(None)));
        assert!(!close.relire_a_l_arret());
    }
}
