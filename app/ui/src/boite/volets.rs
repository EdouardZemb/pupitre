//! Les volets, à droite de la liste : l'idée choisie, ses captations et leur lecture simple, les
//! idées retirées, le journal du fonds et l'import d'un dossier.

use commandes::{
    Captation, CaptationVue, ChoixDuType, DossierInspecte, LigneDeLaBoite, StemVu, TypeVu,
};
use leptos::html;
use leptos::prelude::*;
use leptos::web_sys::HtmlAudioElement;

use crate::ecoute::{
    CaptationMontree, TYPES_DE_STEM, captation_montree, captation_relue, cle_d_un_stem,
    cle_d_une_captation, libelle_du_type, lignes_du_midi, nom_de_l_ecoute, stem_montre, stem_relu,
    titre_de_la_captation, titre_du_stem, type_a_demander, type_du_libelle, type_en_mots,
};
use crate::import::{
    ChoixDOrigine, IMPORT_ARRETE, IMPORT_OUVERT_AILLEURS, IMPORT_REPRIS, fichiers_par_nature,
    ligne_d_une_declaration_reprise, lignes_d_un_dossier, lignes_du_rapport, nom_du_dossier,
    place_a_verser,
};
use crate::natif;

use super::ecran::Ecran;
use super::etat::EtatDeLaBoite;
use super::fenetre::Etalon;
use super::focus::{
    Commande, ControleDUneLigne, GesteDUneLigne, Liste, ce_que_le_volet_offre,
    focus_apres_le_geste, focus_de_la_ligne, libelle_apres_le_geste,
};
use super::gestes::{a_regrouper_dans, envoi_au_clavier};
use super::textes::{
    ANNULER_LE_DERNIER_REGROUPEMENT, CASE_VIDE, VIDER_LES_CHOIX, cle_de_la_ligne, date_locale,
    entete_du_journal, etat_de_l_idee, etiquettes_de_la_ligne, libelle_du_regroupement,
    ligne_du_journal, texte_de_la_ligne, texte_ou_tiret,
};

/// Une idée retirée, de rang `index` dans la fenêtre lue : sa date, son texte ou le nom de son
/// fichier (`texte_de_la_ligne`), coupé sur une ligne, ses étiquettes, et « Rétablir ».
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

/// Ce que l'appareil dit du type `type_mime` : `canPlayType`, par
/// `HtmlMediaElement::can_play_type`, sur un élément audio détaché, jamais monté ni lu :
/// `"maybe"`, `"probably"` ou `""` ; sans élément audio, `""`.
fn ce_que_dit_l_appareil(type_mime: &str) -> String {
    HtmlAudioElement::new()
        .map(|audio| audio.can_play_type(type_mime))
        .unwrap_or_default()
}

/// Les lignes d'une captation, d'un stem ou d'un MIDI montrés, une puce chacune ; la première,
/// « Nom d'origine : … », porte `id`, qui décrit les boutons de la captation (`aria-describedby`).
fn lignes_montrees(lignes: Vec<String>, id: Option<String>) -> impl IntoView {
    let lignes = lignes
        .into_iter()
        .enumerate()
        .map(|(rang, ligne)| {
            let id = if rang == 0 { id.clone() } else { None };
            view! { <li id=id>{ligne}</li> }
        })
        .collect_view();
    view! { <ul class="puces">{lignes}</ul> }
}

/// L'écoute d'une prise ou d'un stem montré, `montree` : son élément audio et ses commandes, sans
/// rien lire d'office (`preload="none"`), nommé `nom` (`nom_de_l_ecoute`), dont l'évènement
/// `error` passe la captation montrée à `apres_une_erreur` (`apres_une_erreur_de_lecture`) ; ou
/// le constat, « Lecture impossible sur cet appareil. ».
fn ecoute(ecran: Ecran, montree: RwSignal<CaptationMontree>, nom: String) -> impl IntoView {
    move || {
        let (adresse, constat) = montree.with(|montree| (montree.ecoute.clone(), montree.constat));
        match (adresse, constat) {
            (Some(adresse), _) => view! {
                <audio
                    controls=true
                    preload="none"
                    src=adresse
                    aria-label=nom.clone()
                    on:error=move |_| ecran.apres_une_erreur_de_lecture(montree)
                ></audio>
            }
            .into_any(),
            (None, Some(constat)) => view! { <p class="constat">{constat}</p> }.into_any(),
            (None, None) => ().into_any(),
        }
    }
}

/// « Lire le texte » du texte versé `captation`, décrit par `id_du_nom` : il le lit
/// (`lire_le_texte`) et le montre tel quel, dans un `<pre>`, en nœud de texte, jamais en HTML ;
/// ou le cache, s'il se montre déjà.
fn texte_verse(ecran: Ecran, captation: Captation, id_du_nom: String) -> impl IntoView {
    let texte = RwSignal::new(None::<String>);
    let lire = move |_| {
        if texte.with_untracked(Option::is_some) {
            texte.set(None);
        } else {
            ecran.lire_le_texte(captation.clone(), texte);
        }
    };
    view! {
        <div>
            <button
                type="button"
                aria-describedby=id_du_nom
                aria-expanded=move || texte.with(Option::is_some).to_string()
                on:click=lire
            >
                "Lire le texte"
            </button>
        </div>
        {move || texte.get().map(|texte| view! { <pre class="texte-verse">{texte}</pre> })}
    }
}

/// Le libellé du type `type_vu`, proposé, gardé ou choisi (`libelle_du_type`).
fn libelle_courant(type_vu: &TypeVu) -> &'static str {
    match type_vu {
        TypeVu::Propose(type_de_stem)
        | TypeVu::Garde(type_de_stem)
        | TypeVu::Choisi(type_de_stem) => libelle_du_type(type_de_stem.clone()),
    }
}

/// Les gestes du stem `stem` de la prise `prise`, décrits par `id_du_nom`, relus de sa vue `vu` :
/// « Garder », tant que son type est en attente ; « Choisir le type », la liste des douze
/// libellés, son type courant choisi, et « Choisir ce type », qui envoie le type choisi :
/// parcourir la liste au clavier n'envoie rien. Ils restent montés quand l'idée se relit, et le
/// focus d'un geste reste dans la ligne (`focus_apres_le_geste`) : « Garder » fait ne s'offre
/// plus, et le focus va à la liste, qui le suit. Après chaque geste, fait ou refusé, la liste
/// revient au type du stem (`libelle_apres_le_geste`), avant que le focus ne la rejoigne : déplacée
/// avant « Garder », ou laissée sur le type d'un « Choisir ce type » refusé, elle ne montre pas un
/// type que le stem n'a pas.
fn gestes_du_stem(
    ecran: Ecran,
    prise: String,
    stem: String,
    id_du_nom: String,
    vu: Memo<StemVu>,
) -> impl IntoView {
    let en_attente =
        Memo::new(move |_| vu.with(|stem| matches!(stem.type_de_stem, TypeVu::Propose(_))));
    let courant = Memo::new(move |_| vu.with(|stem| libelle_courant(&stem.type_de_stem)));
    let liste = NodeRef::<html::Select>::new();
    let porter = move |controle: Option<ControleDUneLigne>| {
        if controle == Some(ControleDUneLigne::ChoisirLeType)
            && let Some(liste) = liste.get_untracked()
        {
            let _ = liste.focus();
        }
    };
    // La liste reprend le libellé du type du stem après le geste ; une ligne partie entre-temps
    // n'a plus de liste à remettre.
    let remettre = move |choisi: Option<&'static str>, fait: bool| {
        let liste = liste.try_get_untracked().flatten();
        if let (Some(liste), Some(courant)) = (liste, courant.try_get_untracked()) {
            liste.set_value(libelle_apres_le_geste(choisi, fait, courant));
        }
    };
    let garder = {
        let (prise, stem, id) = (prise.clone(), stem.clone(), id_du_nom.clone());
        move || {
            en_attente.get().then(|| {
                let (prise, stem) = (prise.clone(), stem.clone());
                let garder = move |_| {
                    ecran.choisir_le_type(
                        prise.clone(),
                        stem.clone(),
                        ChoixDuType::Garder,
                        move |fait| {
                            remettre(None, fait);
                            porter(focus_apres_le_geste(GesteDUneLigne::Garder, fait));
                        },
                    );
                };
                view! {
                    <div>
                        <button type="button" aria-describedby=id.clone() on:click=garder>
                            "Garder"
                        </button>
                    </div>
                }
            })
        }
    };
    let options = TYPES_DE_STEM
        .into_iter()
        .map(|type_de_stem| {
            let libelle = libelle_du_type(type_de_stem);
            view! {
                <option value=libelle prop:selected=move || courant.get() == libelle>
                    {libelle}
                </option>
            }
        })
        .collect_view();
    let choisir = move |_| {
        let choisi = liste.get_untracked().map(|liste| liste.value());
        if let Some(type_de_stem) = choisi.as_deref().and_then(type_du_libelle) {
            let libelle = libelle_du_type(type_de_stem.clone());
            ecran.choisir_le_type(
                prise.clone(),
                stem.clone(),
                ChoixDuType::Choisir(type_de_stem),
                move |fait| {
                    remettre(Some(libelle), fait);
                    porter(focus_apres_le_geste(GesteDUneLigne::ChoisirCeType, fait));
                },
            );
        }
    };
    view! {
        {garder}
        <div class="choix-du-type">
            <label class="champ">
                "Choisir le type"
                <select node_ref=liste aria-describedby=id_du_nom.clone()>
                    {options}
                </select>
            </label>
            <button type="button" aria-describedby=id_du_nom on:click=choisir>
                "Choisir ce type"
            </button>
        </div>
    }
}

/// Un stem de la prise `prise`, relu de la vue de sa captation, `captation`, par sa clé
/// (`stem_relu`) : son titre, ses lignes (ses noms, son format, sa durée), son type en mots,
/// jamais par son seul glyphe (`type_en_mots` : le texte, caché aux lecteurs d'écran, puis son nom
/// accessible, caché à l'écran), en italique s'il est en attente ; ses gestes, d'une idée qui
/// n'est pas retirée (`trier`) ; son écoute, seul ; son MIDI, ou `—`. Seuls son type et ses gestes
/// suivent l'idée relue : son écoute, qui ne tient qu'à son empreinte et à son format, reste
/// montée.
fn stem_du_volet(
    ecran: Ecran,
    trier: Signal<bool>,
    prise: String,
    captation: Memo<CaptationVue>,
    stem: StemVu,
) -> impl IntoView {
    let cle = cle_d_un_stem(&stem);
    let id_du_nom = format!("nom-{prise}-{cle}");
    let vu = {
        let (cle, initial) = (cle.clone(), stem.clone());
        Memo::new(move |avant: Option<&StemVu>| {
            captation
                .with(|vue| stem_relu(&vue.stems, &cle))
                .or_else(|| avant.cloned())
                .unwrap_or_else(|| initial.clone())
        })
    };
    let reponse = type_a_demander(&stem.faits).map(ce_que_dit_l_appareil);
    let montree = RwSignal::new(stem_montre(&stem, reponse.as_deref()));
    let lignes = montree.with_untracked(|montree| montree.lignes.clone());
    let en_mots = Memo::new(move |_| vu.with(|stem| type_en_mots(&stem.type_de_stem)));
    let classe = move || {
        if en_mots.with(|(_, _, italique)| *italique) {
            "type-de-stem proposition"
        } else {
            "type-de-stem"
        }
    };
    let texte = move || en_mots.with(|(texte, _, _)| texte.clone());
    let nom_accessible = move || en_mots.with(|(_, nom, _)| nom.clone());
    let midi = match &stem.midi {
        Some(midi) => view! {
            <p>"MIDI du stem :"</p>
            {lignes_montrees(lignes_du_midi(midi), None)}
        }
        .into_any(),
        None => view! { <p>"MIDI du stem : —"</p> }.into_any(),
    };
    let gestes = {
        let id = id_du_nom.clone();
        move || {
            trier
                .get()
                .then(|| gestes_du_stem(ecran, prise.clone(), cle.clone(), id.clone(), vu))
        }
    };
    view! {
        <h5>{titre_du_stem(&stem)}</h5>
        {lignes_montrees(lignes, Some(id_du_nom))}
        <p>
            "Type : "
            <span class=classe aria-hidden="true">
                {texte}
            </span>
            <span class="lecteur-seul">{nom_accessible}</span>
        </p>
        {gestes}
        {ecoute(ecran, montree, nom_de_l_ecoute(&stem.noms, "ce stem"))}
        {midi}
    }
}

/// Le choix d'origine d'une captation, du groupe radio `groupe` : « De la main de Sacha » et
/// « Générée par », chacun coché si `choix` est de sa sorte, puis le champ « Nom du générateur »
/// (`nom`). Taper un nom choisit « Générée par » ; une autre origine choisie garde le nom tapé.
fn choix_d_origine(
    groupe: String,
    choix: RwSignal<ChoixDOrigine>,
    nom: RwSignal<String>,
) -> impl IntoView {
    let boutons = APRES_L_IMPORT
        .iter()
        .map(|&sorte| {
            let cochee = move || choix.with(|choix| Sorte::de(choix) == sorte);
            let choisir = move |_| choix.set(sorte.origine(&nom.get_untracked()));
            view! {
                <label class="choix">
                    <input type="radio" name=groupe.clone() prop:checked=cochee on:change=choisir />
                    {sorte.libelle()}
                </label>
            }
        })
        .collect_view();
    let taper = move |ev: leptos::ev::Event| {
        let tape = event_target_value(&ev);
        choix.set(ChoixDOrigine::Generee(tape.clone()));
        nom.set(tape);
    };
    view! {
        <fieldset class="reglage">
            <legend>"Origine :"</legend>
            <div class="choix-en-ligne">
                {boutons}
                <label class="champ">
                    "Nom du générateur"
                    <input type="text" prop:value=move || nom.get() on:input=taper />
                </label>
            </div>
        </fieldset>
    }
}

/// « Déclarer l'origine… » de la captation `captation`, décrite par `id_du_nom` : il montre ou
/// cache son choix d'origine (`choix_d_origine`), sans « Aucune origine », puisqu'une origine
/// déclarée ne se retire pas, « De la main de Sacha » d'abord, et « Déclarer cette origine »
/// (`declarer_l_origine_d_une_captation`), dont l'issue et l'avertissement vont au bandeau ; fait,
/// le choix se cache, et le focus va à « Déclarer l'origine… » (`focus_apres_le_geste`), avant
/// que « Déclarer cette origine » ne disparaisse.
fn origine_de_la_captation(ecran: Ecran, captation: Captation, id_du_nom: String) -> impl IntoView {
    let montre = RwSignal::new(false);
    let choix = RwSignal::new(ChoixDOrigine::Main);
    let nom = RwSignal::new(String::new());
    let ouvrir = NodeRef::<html::Button>::new();
    let groupe = format!("origine-de-{}", captation.empreinte);
    let apres = move |fait: bool| {
        if focus_apres_le_geste(GesteDUneLigne::DeclarerCetteOrigine, fait)
            == Some(ControleDUneLigne::DeclarerLOrigine)
            && let Some(ouvrir) = ouvrir.get_untracked()
        {
            let _ = ouvrir.focus();
        }
        if fait {
            montre.set(false);
        }
    };
    view! {
        <div>
            <button
                type="button"
                node_ref=ouvrir
                aria-describedby=id_du_nom
                aria-expanded=move || montre.get().to_string()
                on:click=move |_| montre.update(|montre| *montre = !*montre)
            >
                "Déclarer l'origine…"
            </button>
        </div>
        <Show when=move || montre.get()>
            {choix_d_origine(groupe.clone(), choix, nom)}
            <div>
                <button
                    type="button"
                    on:click={
                        let captation = captation.clone();
                        move |_| {
                            let choisie = choix.get_untracked();
                            ecran
                                .declarer_l_origine_d_une_captation(
                                    captation.clone(),
                                    &choisie,
                                    apres,
                                );
                        }
                    }
                >
                    "Déclarer cette origine"
                </button>
            </div>
        </Show>
    }
}

/// La case « À regrouper » de la captation `captation`, décrite par `id_du_nom` : cochée, la
/// captation entre dans les choix du regroupement (`EtatDeLaBoite::a_regrouper`), avec la
/// naissance de l'idée du volet, qu'elle quitterait ; décochée, elle en sort. La case suit les
/// choix sans se redessiner : le focus y reste.
fn case_a_regrouper(ecran: Ecran, captation: Captation, id_du_nom: String) -> impl IntoView {
    let boite = ecran.boite;
    let cochee = {
        let captation = captation.clone();
        move || {
            boite
                .a_regrouper
                .with(|choisies| choisies.iter().any(|(c, _)| *c == captation))
        }
    };
    let cocher = move |ev: leptos::ev::Event| {
        let coche = event_target_checked(&ev);
        let le = boite
            .idee
            .with_untracked(|idee| idee.as_ref().map(|idee| idee.vue.le));
        boite.a_regrouper.update(|choisies| {
            choisies.retain(|(c, _)| *c != captation);
            if coche && let Some(le) = le {
                choisies.push((captation.clone(), le));
            }
        });
    };
    view! {
        <label class="choix">
            <input
                type="checkbox"
                aria-describedby=id_du_nom
                prop:checked=cochee
                on:change=cocher
            />
            "À regrouper"
        </label>
    }
}

/// Une captation de l'idée, sa ligne dans le volet (R25), relue de l'idée du volet par sa clé
/// (`captation_relue`) : son titre (`titre_de_la_captation`), ses lignes en mots
/// (`captation_montree`) ; une prise, son écoute, ou le constat, `canPlayType` demandé seulement
/// d'un format qui a un type (`type_a_demander`) ; un texte versé, « Lire le texte » ; une prise
/// en stems, chacun de ses stems, par sa clé (`cle_d_un_stem`) ; d'une idée qui n'est pas retirée
/// (`trier`), « Déclarer l'origine… » et la case « À regrouper » (`case_a_regrouper`). Ni
/// identifiant ni empreinte à l'écran. Seules ses lignes, que change son origine, et ses stems
/// suivent l'idée relue : son écoute, qui ne tient qu'à son empreinte et à son format, son texte
/// lu et sa case restent montés, et le focus qu'ils portent y reste.
fn captation_du_volet(ecran: Ecran, trier: Signal<bool>, vue: CaptationVue) -> impl IntoView {
    let cle = cle_d_une_captation(&vue);
    let id_du_nom = format!("nom-{cle}");
    let relue = {
        let (boite, cle, initiale) = (ecran.boite, cle.clone(), vue.clone());
        Memo::new(move |avant: Option<&CaptationVue>| {
            boite
                .idee
                .with(|idee| {
                    idee.as_ref()
                        .and_then(|idee| captation_relue(&idee.vue.captations_vues, &cle))
                })
                .or_else(|| avant.cloned())
                .unwrap_or_else(|| initiale.clone())
        })
    };
    let prise_seule = vue.captation.sorte == commandes::Sorte::Prise && vue.stems.is_empty();
    let reponse = if prise_seule {
        type_a_demander(&vue.faits).map(ce_que_dit_l_appareil)
    } else {
        None
    };
    let montree = RwSignal::new(captation_montree(&vue, reponse.as_deref()));
    let lignes =
        Memo::new(move |_| relue.with(|vue| captation_montree(vue, reponse.as_deref()).lignes));
    let ecouter = prise_seule
        .then(|| ecoute(ecran, montree, nom_de_l_ecoute(&vue.noms, "cette prise")).into_any());
    let lire = (vue.captation.sorte == commandes::Sorte::TexteVerse)
        .then(|| texte_verse(ecran, vue.captation.clone(), id_du_nom.clone()));
    let stems = (!vue.stems.is_empty()).then(|| {
        let prise = cle.clone();
        let stems = move || relue.with(|vue| vue.stems.clone());
        let stem = move |stem: StemVu| {
            let stem = stem_du_volet(ecran, trier, prise.clone(), relue, stem);
            view! { <li class="stem">{stem}</li> }
        };
        view! {
            <ul class="stems">
                <For each=stems key=cle_d_un_stem children=stem />
            </ul>
        }
    });
    let declarer = {
        let (captation, id) = (vue.captation.clone(), id_du_nom.clone());
        move || {
            trier
                .get()
                .then(|| origine_de_la_captation(ecran, captation.clone(), id.clone()))
        }
    };
    let regrouper = {
        let (captation, id) = (vue.captation.clone(), id_du_nom.clone());
        move || {
            trier
                .get()
                .then(|| case_a_regrouper(ecran, captation.clone(), id.clone()))
        }
    };
    let lignes = move || lignes_montrees(lignes.get(), Some(id_du_nom.clone()));
    view! {
        <li class="captation">
            <h4>{titre_de_la_captation(&vue)}</h4>
            {lignes}
            {ecouter}
            {lire}
            {stems}
            {declarer}
            {regrouper}
        </li>
    }
}

/// Le volet de l'idée choisie : son titre, qui prend le focus à l'ouverture, « Fermer », le texte
/// entier, ce que l'idée est, en mots, « Texte complété » et « Compléter », ses étiquettes, chacune
/// avec « Ôter », « Étiquette » et « Poser l'étiquette », ses liens, chacun avec « Délier », ses
/// captations, une ligne chacune (`captation_du_volet`) ; s'il y a des captations choisies
/// qu'elle ne porte pas encore, « Regrouper ici (N) » (`regrouper_ici`), et dessous,
/// `ANNULER_LE_DERNIER_REGROUPEMENT`, qui le décrit (R21 ; V10) ; s'il y a des captations
/// choisies, « Vider les choix » (`vider_les_choix`) ; et « Retirer », ou « Rétablir »
/// pour une idée retirée. Les champs et leurs boutons restent montés quand l'idée se relit, une
/// captation et ses stems aussi, par leur clé (`cle_d_une_captation`) : le focus qu'ils portent y
/// reste.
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
    let trier_une_captation = Signal::derive(trier);
    let captations = move || {
        boite.idee.with(|idee| {
            idee.as_ref()
                .map(|i| i.vue.captations_vues.clone())
                .unwrap_or_default()
        })
    };
    // Les captations choisies que l'idée du volet ne porte pas encore : « Regrouper ici (N) » les
    // compte, et ne s'offre que s'il y en a, d'une idée qui n'est pas retirée.
    let a_regrouper_ici = move || {
        boite.a_regrouper.with(|choisies| {
            boite.idee.with(|idee| {
                idee.as_ref()
                    .map_or(0, |i| a_regrouper_dans(choisies, &i.vue.captations).count())
            })
        })
    };
    let regrouper_offert = move || trier() && a_regrouper_ici() > 0;
    // « Vider les choix » paraît dès qu'une captation est choisie, d'une idée qui n'est pas
    // retirée, même quand l'idée du volet les porte toutes.
    let vider_offert = move || trier() && boite.a_regrouper.with(|choisies| !choisies.is_empty());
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
            <h3>"Captations"</h3>
            <p hidden=move || !captations().is_empty()>{CASE_VIDE}</p>
            <ul class="captations">
                <For
                    each=captations
                    key=cle_d_une_captation
                    children=move |vue: CaptationVue| {
                        captation_du_volet(ecran, trier_une_captation, vue)
                    }
                />
            </ul>
            <Show when=vider_offert>
                <div>
                    <Show when=regrouper_offert>
                        <button
                            type="button"
                            aria-describedby="annuler-le-dernier-regroupement"
                            on:click=move |_| ecran.regrouper_ici()
                        >
                            {move || libelle_du_regroupement(a_regrouper_ici())}
                        </button>
                    </Show>
                    <button type="button" on:click=move |_| ecran.vider_les_choix()>
                        {VIDER_LES_CHOIX}
                    </button>
                </div>
                <Show when=regrouper_offert>
                    <p id="annuler-le-dernier-regroupement">{ANNULER_LE_DERNIER_REGROUPEMENT}</p>
                </Show>
            </Show>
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
