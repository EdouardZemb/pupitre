//! L'import d'un dossier à l'écran (CAP-03) : ce que l'écran en décide sans rien demander à
//! l'établi. La conduite d'un import ouvert, unité par unité, chaque réponse attendue avant la
//! suivante (question 1) ; la relecture de la boîte qu'appelle la réponse d'une unité, à la fin
//! seulement (point de revue 6) ; les déclarations que l'écran envoie (balayage Q2) ; et ce que
//! disent un dossier inspecté, une déclaration reprise, la place et le rapport, sans identifiant
//! ni empreinte.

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
        // fois, à la réponse acceptée de la clôture ; la requête en cours, l'écran la garde. Le
        // test garde la décision, pure : la relecture elle-même demande l'établi.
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
    }
}
