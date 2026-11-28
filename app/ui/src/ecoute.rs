//! La vue d'une idée importée et la lecture simple (CAP-03 · 12 ; § 40 · 7.5) : ce que le volet
//! de l'idée montre de chaque captation, sa ligne dans le volet (R25) : son titre, ses noms, son
//! origine déclarée et ses faits, en mots, un fait absent écrit `—` ; le type d'un stem, jamais
//! dit par son seul glyphe ; l'adresse où le protocole sert l'audio d'une prise ou d'un stem ; et
//! le constat d'une prise que la lecture simple de l'appareil ne sait pas jouer, sans erreur. Des
//! règles pures : l'écran demande `canPlayType` à l'appareil, d'un format qui a un type
//! (`type_a_demander`), et passe sa réponse ; l'évènement `error` d'un élément audio passe la
//! captation montrée à `apres_une_erreur`. Aucun identifiant ni empreinte dans un texte montré :
//! l'empreinte ne sert qu'à l'adresse.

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
}
