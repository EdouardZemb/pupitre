//! Les volets, à droite de la liste : l'idée choisie, les idées retirées, le journal du fonds et
//! l'import d'un dossier.

use commandes::{DossierInspecte, LigneDeLaBoite};
use leptos::html;
use leptos::prelude::*;

use crate::import::{
    ChoixDOrigine, IMPORT_ARRETE, IMPORT_OUVERT_AILLEURS, IMPORT_REPRIS, fichiers_par_nature,
    ligne_d_une_declaration_reprise, lignes_d_un_dossier, lignes_du_rapport, nom_du_dossier,
    place_a_verser,
};
use crate::natif;

use super::ecran::Ecran;
use super::etat::EtatDeLaBoite;
use super::fenetre::Etalon;
use super::focus::{Commande, Liste, ce_que_le_volet_offre, focus_de_la_ligne};
use super::gestes::envoi_au_clavier;
use super::textes::{
    CASE_VIDE, cle_de_la_ligne, date_locale, entete_du_journal, etat_de_l_idee,
    etiquettes_de_la_ligne, ligne_du_journal, texte_de_la_ligne, texte_ou_tiret,
};

/// Une idée retirée, de rang `index` dans la fenêtre lue : sa date, son texte coupé sur une ligne,
/// ses étiquettes, et « Rétablir ».
fn ligne_retiree(ecran: Ecran, index: ReadSignal<usize>, ligne: LigneDeLaBoite) -> impl IntoView {
    let boite = ecran.boite;
    let date = date_locale(ligne.le);
    let texte = texte_de_la_ligne(&ligne);
    let nom_du_bouton = format!("Rétablir : {date} · {texte}");
    let cellules = [date, texte, etiquettes_de_la_ligne(&ligne)];
    let (id, le) = (ligne.idee, ligne.le);
    let bouton = NodeRef::<html::Button>::new();
    focus_de_la_ligne(ecran, id.clone(), move |commande| match commande {
        Commande::Retablir => bouton.get().map(Into::into),
        Commande::Choisir | Commande::Cocher => None,
    });
    // Le rang de la ligne dans la liste, compté de zéro.
    let rang_dans_la_liste = move || {
        let debut = boite
            .retirees
            .with_untracked(|lues| lues.as_ref().map_or(0, |lues| lues.fenetre.debut));
        u64::from(debut) + index.get_untracked() as u64
    };
    // La commande prise se garde ; venu du dehors sur une ligne cachée, le focus va ensuite à une
    // ligne vue, qui se garde à son tour.
    let bouton_pris = {
        let id = id.clone();
        move |ev: leptos::ev::FocusEvent| {
            ecran.garder(&id, Commande::Retablir);
            ecran.entrer_dans_la_liste(&ev, Liste::Retirees, rang_dans_la_liste());
        }
    };
    let rang = move || {
        let debut = boite
            .retirees
            .with(|lues| lues.as_ref().map_or(0, |lues| lues.fenetre.debut));
        (u64::from(debut) + index.get() as u64 + 1).to_string()
    };
    let total = move || {
        boite
            .retirees
            .with(|lues| lues.as_ref().map_or(0, |lues| lues.vue.total))
            .to_string()
    };
    view! {
        <div class="ligne" role="listitem" aria-posinset=rang aria-setsize=total>
            <span class="cellules retiree">
                {cellules
                    .into_iter()
                    .map(|cellule| view! { <span class="cellule">{cellule}</span> })
                    .collect_view()}
            </span>
            <button
                type="button"
                class="retablir"
                aria-label=nom_du_bouton
                node_ref=bouton
                on:focus=bouton_pris
                on:click=move |_| ecran.retablir(id.clone(), le)
            >
                "Rétablir"
            </button>
        </div>
    }
}

/// Le volet de l'idée choisie : son titre, qui prend le focus à l'ouverture, « Fermer », le texte
/// entier, ce que l'idée est, en mots, « Texte complété » et « Compléter », ses étiquettes, chacune
/// avec « Ôter », « Étiquette » et « Poser l'étiquette », ses liens, chacun avec « Délier », et
/// « Retirer », ou « Rétablir » pour une idée retirée. Les champs et leurs boutons restent montés
/// quand l'idée se relit : le focus qu'ils portent y reste.
#[component]
pub(super) fn VoletDeLIdee(ecran: Ecran) -> impl IntoView {
    let boite = ecran.boite;
    let titre = move || {
        boite.idee.with(|idee| match idee {
            Some(idee) => format!("Idée du {}", date_locale(idee.vue.le)),
            None => "Idée".to_string(),
        })
    };
    let texte = move || {
        boite.idee.with(|idee| {
            idee.as_ref()
                .map(|i| texte_ou_tiret(i.vue.texte.as_deref()))
        })
    };
    let ce_qu_elle_est = move || {
        boite
            .idee
            .with(|idee| idee.as_ref().map(|i| etat_de_l_idee(&i.vue)))
    };
    let etiquettes = move || {
        boite.idee.with(|idee| {
            idee.as_ref()
                .map(|i| i.vue.etiquettes.clone())
                .unwrap_or_default()
        })
    };
    let liens = move || {
        boite
            .idee
            .with(|idee| idee.as_ref().map(|i| i.liens.clone()).unwrap_or_default())
    };
    let offerts = move || {
        ce_que_le_volet_offre(
            boite
                .idee
                .with(|idee| idee.as_ref().is_some_and(|i| i.vue.retiree.is_some())),
        )
    };
    let trier = move || offerts().trier;
    let poser_au_clavier = move |ev: leptos::ev::KeyboardEvent| {
        if envoi_au_clavier(&ev.key(), ev.repeat(), ev.is_composing()) {
            ev.prevent_default();
            ecran.poser_l_etiquette();
        }
    };
    view! {
        <aside id="volet-de-l-idee" class="volet" aria-labelledby="titre-de-l-idee">
            <div class="volet-haut">
                <h2 id="titre-de-l-idee" tabindex="-1" node_ref=ecran.titre_de_l_idee>
                    {titre}
                </h2>
                <button
                    type="button"
                    aria-keyshortcuts="Escape"
                    on:click=move |_| ecran.fermer_l_idee()
                >
                    "Fermer"
                </button>
            </div>
            <p class="texte-entier">{texte}</p>
            <p>{ce_qu_elle_est}</p>
            <Show when=trier>
                <label class="champ">
                    "Texte complété"
                    <textarea
                        rows="3"
                        prop:value=move || boite.brouillon.get()
                        on:input=move |ev| boite.brouillon.set(event_target_value(&ev))
                    ></textarea>
                </label>
                <div>
                    <button type="button" on:click=move |_| ecran.completer()>
                        "Compléter"
                    </button>
                </div>
            </Show>
            <h3>"Étiquettes"</h3>
            <p hidden=move || !etiquettes().is_empty()>{CASE_VIDE}</p>
            <ul class="puces">
                <For
                    each=etiquettes
                    key=|etiquette: &String| etiquette.clone()
                    children=move |etiquette: String| {
                        let nom = format!("Ôter l'étiquette #{etiquette}");
                        let a_oter = etiquette.clone();
                        view! {
                            <li>
                                <span>"#" {etiquette}</span>
                                <Show when=trier>
                                    <button
                                        type="button"
                                        aria-label=nom.clone()
                                        on:click={
                                            let a_oter = a_oter.clone();
                                            move |_| ecran.oter(a_oter.clone())
                                        }
                                    >
                                        "Ôter"
                                    </button>
                                </Show>
                            </li>
                        }
                    }
                />
            </ul>
            <Show when=trier>
                <label class="champ">
                    "Étiquette"
                    <input
                        type="text"
                        prop:value=move || boite.etiquette.get()
                        on:input=move |ev| boite.etiquette.set(event_target_value(&ev))
                        on:keydown=poser_au_clavier
                    />
                </label>
                <div>
                    <button type="button" on:click=move |_| ecran.poser_l_etiquette()>
                        "Poser l'étiquette"
                    </button>
                </div>
            </Show>
            <h3>"Liens"</h3>
            <p hidden=move || !liens().is_empty()>{CASE_VIDE}</p>
            <ul class="puces">
                <For
                    each=liens
                    key=|lien: &(String, String, Option<i64>)| lien.clone()
                    children=move |(autre, nom, le): (String, String, Option<i64>)| {
                        let nom_du_bouton = format!("Délier : {nom}");
                        view! {
                            <li>
                                <span>{nom}</span>
                                <Show when=trier>
                                    <button
                                        type="button"
                                        aria-label=nom_du_bouton.clone()
                                        on:click={
                                            let autre = autre.clone();
                                            move |_| ecran.delier(autre.clone(), le)
                                        }
                                    >
                                        "Délier"
                                    </button>
                                </Show>
                            </li>
                        }
                    }
                />
            </ul>
            <div>
                <button type="button" on:click=move |_| ecran.retirer_ou_retablir()>
                    {move || offerts().dernier}
                </button>
            </div>
        </aside>
    }
}

/// Le volet des idées retirées : son titre, qui prend le focus à l'ouverture, « Fermer », qui rend
/// le focus à « Idées retirées », et leur liste, en fenêtre comme celle de la boîte, chacune avec
/// « Rétablir ». Ses lignes ont la hauteur de celles de la boîte, que mesure l'étalon de la boîte.
/// Monté, il lit la fenêtre que sa liste montre.
#[component]
pub(super) fn VoletDesRetirees(ecran: Ecran) -> impl IntoView {
    let boite = ecran.boite;
    Effect::new(move |_| {
        if ecran.liste_des_retirees.get().is_some() && ecran.etalon(Etalon::Boite).get().is_some() {
            ecran.demander_les_retirees(true);
        }
    });
    let total = move || {
        boite
            .retirees
            .with(|lues| lues.as_ref().map(|lues| lues.vue.total))
    };
    let hauteur_de_la_piste = move || Etalon::Boite.hauteur(total().unwrap_or(0));
    let haut_des_lignes = move || {
        let debut = boite
            .retirees
            .with(|lues| lues.as_ref().map_or(0, |lues| lues.fenetre.debut));
        Etalon::Boite.hauteur(u64::from(debut))
    };
    let lignes = move || {
        boite.retirees.with(|lues| {
            lues.as_ref()
                .map(|lues| lues.vue.lignes.clone())
                .unwrap_or_default()
        })
    };
    view! {
        <aside
            id="volet-des-retirees"
            class="volet volet-des-retirees"
            aria-labelledby="titre-des-retirees"
        >
            <div class="volet-haut">
                <h2 id="titre-des-retirees" tabindex="-1" node_ref=ecran.titre_des_retirees>
                    "Idées retirées"
                </h2>
                <button
                    type="button"
                    aria-keyshortcuts="Escape"
                    on:click=move |_| ecran.fermer_par_echap()
                >
                    "Fermer"
                </button>
            </div>
            <p hidden=move || total() != Some(0)>"Aucune idée retirée."</p>
            <div
                class="liste"
                tabindex="0"
                role="region"
                aria-label="Idées retirées"
                node_ref=ecran.liste_des_retirees
                on:scroll=move |_| ecran.demander_les_retirees(false)
            >
                <div class="piste" style:height=hauteur_de_la_piste>
                    <div class="lignes" role="list" style:top=haut_des_lignes>
                        <ForEnumerate
                            each=lignes
                            key=cle_de_la_ligne
                            children={move |index: ReadSignal<usize>, ligne: LigneDeLaBoite| {
                                ligne_retiree(ecran, index, ligne)
                            }}
                        />
                    </div>
                </div>
            </div>
        </aside>
    }
}

/// Le volet du journal du fonds, en lecture seule : son titre, qui prend le focus à l'ouverture,
/// « Fermer », qui rend le focus à « Journal du fonds », son en-tête (le nombre d'entrées et
/// l'empreinte), et la liste de ses entrées, la plus récente d'abord, en fenêtre comme celle des
/// idées retirées. Chaque ligne se date au décalage de son instant (`natif::decalage_a`) ; elle
/// tient trois lignes de texte, où son message passe à la ligne, et ne se coupe qu'au-delà de la
/// troisième. Sa hauteur, `--ligne-du-journal`, n'est pas celle d'une ligne de la boîte : l'étalon
/// du journal, monté dans le volet, la mesure (`Etalon::Journal`), et la fenêtre, la piste et le
/// haut des lignes rendues se calculent sur elle. Monté, il lit la fenêtre que sa liste montre.
#[component]
pub(super) fn VoletDuJournal(ecran: Ecran) -> impl IntoView {
    let boite = ecran.boite;
    Effect::new(move |_| {
        if ecran.liste_du_journal.get().is_some() && ecran.etalon(Etalon::Journal).get().is_some() {
            ecran.demander_le_journal(true);
        }
    });
    let total = move || boite.journal.with(|lu| lu.as_ref().map(|lu| lu.vue.total));
    let entete = move || {
        boite.journal.with(|lu| {
            lu.as_ref()
                .map(|lu| entete_du_journal(lu.vue.total, &lu.vue.empreinte))
                .unwrap_or_default()
        })
    };
    let hauteur_de_la_piste = move || Etalon::Journal.hauteur(total().unwrap_or(0));
    let haut_des_lignes = move || {
        let debut = boite
            .journal
            .with(|lu| lu.as_ref().map_or(0, |lu| lu.fenetre.debut));
        Etalon::Journal.hauteur(u64::from(debut))
    };
    // Une ligne par entrée, sa clé son rang dans le journal et son texte : deux entrées peuvent
    // porter le même message à la même heure.
    let lignes = move || {
        boite.journal.with(|lu| {
            lu.as_ref()
                .map(|lu| {
                    let debut = u64::from(lu.fenetre.debut);
                    lu.vue
                        .lignes
                        .iter()
                        .enumerate()
                        .map(|(rang, entree)| {
                            let texte = ligne_du_journal(entree, natif::decalage_a(entree.heure));
                            (debut + rang as u64, texte)
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    };
    view! {
        <aside
            id="volet-du-journal"
            class="volet volet-du-journal"
            aria-labelledby="titre-du-journal"
        >
            <div class="etalon" aria-hidden="true">
                <div node_ref=ecran.etalon_du_journal></div>
            </div>
            <div class="volet-haut">
                <h2 id="titre-du-journal" tabindex="-1" node_ref=ecran.titre_du_journal>
                    "Journal du fonds"
                </h2>
                <button
                    type="button"
                    aria-keyshortcuts="Escape"
                    on:click=move |_| ecran.fermer_par_echap()
                >
                    "Fermer"
                </button>
            </div>
            <p>{entete}</p>
            <div
                class="liste"
                tabindex="0"
                role="region"
                aria-label="Entrées du journal"
                node_ref=ecran.liste_du_journal
                on:scroll=move |_| ecran.demander_le_journal(false)
            >
                <div class="piste" style:height=hauteur_de_la_piste>
                    <div class="lignes" role="list" style:top=haut_des_lignes>
                        <For
                            each=lignes
                            key=|(rang, texte)| (*rang, texte.clone())
                            children=move |(rang, texte)| {
                                view! {
                                    <div
                                        class="ligne"
                                        role="listitem"
                                        aria-posinset=(rang + 1).to_string()
                                        aria-setsize=move || total().unwrap_or(0).to_string()
                                    >
                                        <span class="cellules journal">
                                            <span class="cellule">{texte}</span>
                                        </span>
                                    </div>
                                }
                            }
                        />
                    </div>
                </div>
            </div>
        </aside>
    }
}

/// Une origine qu'offre un groupe radio du volet de l'import, sans le nom d'un générateur.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sorte {
    Aucune,
    Main,
    Generee,
}

/// Les origines offertes avant l'import : aucune, de la main de Sacha, ou générée.
const AVANT_L_IMPORT: [Sorte; 3] = [Sorte::Aucune, Sorte::Main, Sorte::Generee];

/// Les origines offertes après l'import, où une origine déclarée ne se retire pas.
const APRES_L_IMPORT: [Sorte; 2] = [Sorte::Main, Sorte::Generee];

impl Sorte {
    /// La sorte de l'origine choisie `origine`.
    fn de(origine: &ChoixDOrigine) -> Self {
        match origine {
            ChoixDOrigine::Aucune => Sorte::Aucune,
            ChoixDOrigine::Main => Sorte::Main,
            ChoixDOrigine::Generee(_) => Sorte::Generee,
        }
    }

    /// Le libellé de son bouton radio.
    fn libelle(self) -> &'static str {
        match self {
            Sorte::Aucune => "Aucune origine",
            Sorte::Main => "De la main de Sacha",
            Sorte::Generee => "Générée par",
        }
    }

    /// L'origine qu'elle choisit, `nom` le nom tapé pour « Générée par ».
    fn origine(self, nom: &str) -> ChoixDOrigine {
        match self {
            Sorte::Aucune => ChoixDOrigine::Aucune,
            Sorte::Main => ChoixDOrigine::Main,
            Sorte::Generee => ChoixDOrigine::Generee(nom.to_string()),
        }
    }
}

/// Le groupe d'origine du dossier de rang `rang` : un bouton radio par sorte de `sortes`, du groupe
/// `origine-<rang>`, chacun coché si l'origine choisie est de sa sorte ; puis le champ « Nom du
/// générateur », dont la liste offre les générateurs du fonds. Taper un nom choisit « Générée
/// par » ; une autre origine choisie garde le nom tapé.
fn origine_du_dossier(
    boite: EtatDeLaBoite,
    rang: usize,
    sortes: &'static [Sorte],
) -> impl IntoView {
    let groupe = format!("origine-{rang}");
    let boutons = sortes
        .iter()
        .map(|&sorte| {
            let cochee = move || {
                boite.a_declarer.with(|dossiers| {
                    dossiers
                        .get(rang)
                        .is_some_and(|dossier| Sorte::de(&dossier.choix.origine) == sorte)
                })
            };
            let choisir = move |_| {
                boite.declarer(rang, |dossier| {
                    dossier.choix.origine = sorte.origine(&dossier.nom);
                });
            };
            view! {
                <label class="choix">
                    <input type="radio" name=groupe.clone() prop:checked=cochee on:change=choisir />
                    {sorte.libelle()}
                </label>
            }
        })
        .collect_view();
    let nom = move || {
        boite.a_declarer.with(|dossiers| {
            dossiers
                .get(rang)
                .map(|dossier| dossier.nom.clone())
                .unwrap_or_default()
        })
    };
    let taper = move |ev: leptos::ev::Event| {
        let nom = event_target_value(&ev);
        boite.declarer(rang, |dossier| {
            dossier.choix.origine = ChoixDOrigine::Generee(nom.clone());
            dossier.nom = nom;
        });
    };
    view! {
        <fieldset class="reglage">
            <legend>"Origine :"</legend>
            <div class="choix-en-ligne">
                {boutons}
                <label class="champ">
                    "Nom du générateur"
                    <input type="text" list="generateurs-du-fonds" prop:value=nom on:input=taper />
                </label>
            </div>
        </fieldset>
    }
}

/// Un dossier de l'inspection, de rang `rang`, avant l'import : un cadre, sa légende son chemin
/// (`lignes_d_un_dossier`), ses fichiers audio, puis ses propositions, en italique, chacune
/// précédée de « ~ » et dite « en attente » ; pour une déclaration reproposée, « Reprendre cette
/// déclaration », qui ne s'applique jamais seule ; la case « Jeu de stems », s'il a un fichier
/// audio ; et son groupe d'origine (balayage Q2).
fn dossier_a_declarer(
    boite: EtatDeLaBoite,
    rang: usize,
    dossier: DossierInspecte,
) -> impl IntoView {
    let mut lignes = lignes_d_un_dossier(&dossier).into_iter();
    let legende = lignes.next().unwrap_or_default();
    let audio = lignes.next().unwrap_or_default();
    let propositions: Vec<String> = lignes.collect();
    let nombre = propositions.len();
    let reproposee = dossier.reproposee.is_some();
    let id_de_la_reproposee = format!("reproposee-{rang}");
    let propositions = propositions
        .into_iter()
        .enumerate()
        .map(|(indice, texte)| {
            // La déclaration reproposée, s'il y en a une, vient en dernier.
            let id = (reproposee && indice + 1 == nombre).then(|| id_de_la_reproposee.clone());
            view! { <p class="proposition" id=id>{texte}</p> }
        })
        .collect_view();
    let reprendre = reproposee.then(|| {
        view! {
            <div>
                <button
                    type="button"
                    aria-describedby=id_de_la_reproposee.clone()
                    on:click=move |_| boite.reprendre_la_declaration(rang)
                >
                    "Reprendre cette déclaration"
                </button>
            </div>
        }
    });
    let jeu = (dossier.audio > 0).then(|| {
        let coche = move || {
            boite.a_declarer.with(|dossiers| {
                dossiers
                    .get(rang)
                    .is_some_and(|dossier| dossier.choix.stems)
            })
        };
        let cocher = move |ev: leptos::ev::Event| {
            let stems = event_target_checked(&ev);
            boite.declarer(rang, |dossier| dossier.choix.stems = stems);
        };
        view! {
            <label class="choix">
                <input type="checkbox" prop:checked=coche on:change=cocher />
                "Jeu de stems"
            </label>
        }
    });
    view! {
        <fieldset class="dossier">
            <legend>{legende}</legend>
            <p>{audio}</p>
            {propositions}
            {reprendre}
            {jeu}
            {origine_du_dossier(boite, rang, &AVANT_L_IMPORT)}
        </fieldset>
    }
}

/// Un dossier de l'inspection, de rang `rang`, après l'import : son chemin, puis « Déclarer
/// l'origine de ce dossier… », qui montre ou cache son groupe d'origine, sans « Aucune origine »,
/// et « Déclarer cette origine », sur les captations que l'import clos a versées sous son chemin
/// (question 23 ; R6).
fn origine_apres_l_import(ecran: Ecran, rang: usize, dossier: DossierInspecte) -> impl IntoView {
    let boite = ecran.boite;
    let id_du_dossier = format!("dossier-de-l-import-{rang}");
    let montre = move || boite.origine_apres.get() == Some(rang);
    view! {
        <li>
            <span id=id_du_dossier.clone()>{nom_du_dossier(&dossier.chemin).to_string()}</span>
            <button
                type="button"
                aria-describedby=id_du_dossier
                aria-expanded=move || montre().to_string()
                on:click=move |_| boite.basculer_l_origine_apres(rang)
            >
                "Déclarer l'origine de ce dossier…"
            </button>
            <Show when=montre>
                {origine_du_dossier(boite, rang, &APRES_L_IMPORT)}
                <div>
                    <button type="button" on:click=move |_| ecran.declarer_l_origine_apres(rang)>
                        "Déclarer cette origine"
                    </button>
                </div>
            </Show>
        </li>
    }
}

/// Le volet de l'import, comme les trois autres : son titre, « Importer un dossier », qui prend le
/// focus à l'ouverture, et « Fermer », inactif pendant l'import ; le nom du dossier choisi et ses
/// fichiers par nature. Avant que l'import ne s'ouvre : la taille à verser et la place libre, ou
/// le manque, qui retire « Verser » ; pour une reprise, sa phrase et ses déclarations, une ligne
/// chacune, sans bouton ni champ, que « Verser » renvoie telles quelles (R2) ; sinon, l'import
/// resté ouvert ailleurs, s'il y en a un (question 35), et chaque dossier, ses propositions et ses
/// choix ; puis « Verser ». L'avancée, dans une région de statut ; pendant l'import, « Arrêter » ;
/// arrêté avant la clôture, son constat. Clos, son rapport, et, pour chaque dossier, « Déclarer
/// l'origine de ce dossier… », tant que le volet reste ouvert. Aucun identifiant ni empreinte.
#[component]
pub(super) fn VoletDeLImport(ecran: Ecran) -> impl IntoView {
    let boite = ecran.boite;
    let en_cours = move || boite.import_en_cours.get();
    let ouvert = move || boite.conduite.with(Option::is_some);
    let clos = move || boite.rapport.with(Option::is_some);
    let nom = move || {
        boite.inspection.with(|inspection| {
            inspection
                .as_ref()
                .map(|inspection| texte_ou_tiret(inspection.nom_du_dossier.as_deref()))
        })
    };
    let par_nature = move || {
        boite.inspection.with(|inspection| {
            inspection
                .as_ref()
                .map(|inspection| fichiers_par_nature(&inspection.fichiers))
        })
    };
    let manque = move || {
        boite
            .inspection
            .with(|inspection| inspection.as_ref().and_then(|i| i.manque.clone()))
    };
    let place_ou_manque = move || {
        boite.inspection.with(|inspection| {
            inspection.as_ref().map(|inspection| {
                inspection
                    .manque
                    .clone()
                    .unwrap_or_else(|| place_a_verser(inspection.a_verser, inspection.libre))
            })
        })
    };
    let reprise = move || {
        boite
            .inspection
            .with(|inspection| inspection.as_ref().is_some_and(|i| i.reprise.is_some()))
    };
    let ailleurs = move || {
        boite
            .inspection
            .with(|inspection| inspection.as_ref().is_some_and(|i| i.ouvert_ailleurs))
    };
    let reprises = move || {
        boite.inspection.with(|inspection| {
            inspection
                .as_ref()
                .map(|i| i.declarations_reprises.clone())
                .unwrap_or_default()
        })
    };
    let dossiers = move || {
        boite.inspection.with(|inspection| {
            inspection
                .as_ref()
                .map(|i| i.dossiers.clone())
                .unwrap_or_default()
        })
    };
    let generateurs = move || {
        boite.inspection.with(|inspection| {
            inspection
                .as_ref()
                .map(|i| i.generateurs.clone())
                .unwrap_or_default()
        })
    };
    let rapport = move || {
        boite
            .rapport
            .with(|rapport| rapport.as_ref().map(lignes_du_rapport).unwrap_or_default())
    };
    let avant_l_ouverture = move || !ouvert();
    let verser_offert = move || !en_cours() && manque().is_none();
    let arreter_offert = move || en_cours() && ouvert();
    let arrete = move || !en_cours() && ouvert() && !clos();
    view! {
        <aside id="volet-de-l-import" class="volet" aria-labelledby="titre-de-l-import">
            <div class="volet-haut">
                <h2 id="titre-de-l-import" tabindex="-1" node_ref=ecran.titre_de_l_import>
                    "Importer un dossier"
                </h2>
                <button
                    type="button"
                    aria-keyshortcuts="Escape"
                    aria-disabled=move || en_cours().then_some("true")
                    on:click=move |_| ecran.fermer_par_echap()
                >
                    "Fermer"
                </button>
            </div>
            <p class="nom-du-dossier">{nom}</p>
            <p>{par_nature}</p>
            <datalist id="generateurs-du-fonds">
                <For
                    each=generateurs
                    key=|nom: &String| nom.clone()
                    children=|nom: String| view! { <option value=nom></option> }
                />
            </datalist>
            <Show when=avant_l_ouverture>
                <p>{place_ou_manque}</p>
                <Show
                    when=reprise
                    fallback=move || {
                        view! {
                            <Show when=ailleurs>
                                <p>{IMPORT_OUVERT_AILLEURS}</p>
                            </Show>
                            {move || {
                                dossiers()
                                    .into_iter()
                                    .enumerate()
                                    .map(|(rang, dossier)| dossier_a_declarer(boite, rang, dossier))
                                    .collect_view()
                            }}
                        }
                    }
                >
                    <p>{IMPORT_REPRIS}</p>
                    <ul class="puces">
                        {move || {
                            reprises()
                                .into_iter()
                                .map(|declaration| {
                                    let chemin = nom_du_dossier(&declaration.chemin).to_string();
                                    let ligne = ligne_d_une_declaration_reprise(&declaration);
                                    view! {
                                        <li>
                                            <span class="chemin">{chemin} " :"</span>
                                            <span>{ligne}</span>
                                        </li>
                                    }
                                })
                                .collect_view()
                        }}
                    </ul>
                </Show>
                <Show when=verser_offert>
                    <div>
                        <button type="button" on:click=move |_| ecran.verser()>
                            "Verser"
                        </button>
                    </div>
                </Show>
            </Show>
            <p class="avancee" role="status">
                {move || boite.avancee.get()}
            </p>
            <Show when=arreter_offert>
                <div>
                    <button type="button" on:click=move |_| ecran.arreter_l_import()>
                        "Arrêter"
                    </button>
                </div>
            </Show>
            <Show when=arrete>
                <p>{IMPORT_ARRETE}</p>
            </Show>
            <Show when=clos>
                <h3>"Rapport d'import"</h3>
                <ul class="puces">
                    {move || {
                        rapport()
                            .into_iter()
                            .map(|ligne| view! { <li>{ligne}</li> })
                            .collect_view()
                    }}
                </ul>
                <h3>"Origine des dossiers"</h3>
                <ul class="puces dossiers-de-l-import">
                    {move || {
                        dossiers()
                            .into_iter()
                            .enumerate()
                            .map(|(rang, dossier)| origine_apres_l_import(ecran, rang, dossier))
                            .collect_view()
                    }}
                </ul>
            </Show>
        </aside>
    }
}
