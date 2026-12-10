//! Le dossier de l'essai installé : `dossier_a_verser <dossier>` y écrit quinze fichiers
//! inventés, aux octets calculés, que la maîtrise d'ouvrage importe dans l'établi installé.
//! Aucun son ni aucun texte n'est tiré d'une chanson : les sons sont des notes calculées en
//! entiers, sans fichier ni hasard ; le ChordPro et le texte en Latin-1 sont inventés. Le
//! programme ne lit pas l'horloge. Il refuse un dossier qui existe et n'est pas vide, et n'y
//! écrit rien ; un dossier absent se crée, avec ses parents, et un dossier vide se remplit.
//!
//! Les fichiers, et ce que l'import en fait, d'après les règles du noyau :
//!
//! - `Démos/Démo 1.wav` (deux secondes) et `Démos/Démo 2.wav` (trois secondes) : des WAV de
//!   8 000 Hz, mono, 8 bits ; `Démos/Copie de Démo 1.wav`, les octets de `Démo 1.wav`. La copie
//!   est rangée avant lui (« C » précède « D ») : elle se verse, et `Démo 1.wav` se dédoublonne
//!   (`rapport::comptes`) ; le premier nom vu de leur contenu est celui de la copie
//!   (`origine::premier_nom_vu`).
//! - `Démos/Démo d'hiver 2 - 01_06_2015 18.42.m4a`, une boîte `ftyp` seule, et `Démos/Pont.aiff`,
//!   un en-tête `FORM AIFF` et une seconde de son : deux prises, leur format pour seul fait
//!   (`import::Faits::d_un_audio`).
//! - `Jeu A/voix.wav`, `Jeu A/basse.wav` et `Jeu A/batterie.wav` : deux secondes et demie
//!   chacun, les mêmes trames, des contenus distincts ; `Jeu A/voix.mid`, un SMF 1 de la mélodie
//!   de la voix, le MIDI du stem `voix` (`stems::stem_du_midi`).
//! - `Textes/Pont du soir.cho`, un ChordPro en UTF-8 ; `Textes/Ancien.txt`, en Latin-1,
//!   illisible (`entete::decoder_le_texte`).
//! - `Divers/archive.zip`, une archive vide, et `Divers/notice.pdf`, une page blanche : ignorés
//!   (`signature::reconnaitre`).
//! - `Générées/Boucle 1.wav` (une seconde) et `Générées/Boucle 2.wav` (une seconde et demie).
//!
//! Seul `Jeu A` propose un jeu de stems : `stems::jeu_propose` en proposerait un dès que deux WAV
//! distincts d'un même dossier ont les mêmes trames à la même fréquence. Les WAV de `Démos`, et
//! ceux de `Générées`, ont donc chacun leur durée ; la copie, aux octets égaux, n'est pas un
//! second WAV distinct.
//!
//! Le test du programme engendre le dossier dans un dossier jetable, l'importe par les services,
//! sur la source sur fichiers (`stockage::source::SourceSurFichiers`), et affirme ce que l'essai
//! doit voir ; `cargo test -p stockage` le lance (`test = true`).

use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// La fréquence d'échantillonnage de chaque son, en hertz.
const FREQUENCE: u32 = 8_000;

/// Les trames d'une note d'une demi-seconde.
const DEMI_SECONDE: usize = 4_000;

/// Les trames d'une note d'un quart de seconde.
const QUART_DE_SECONDE: usize = 2_000;

/// Les trames de l'attaque et de l'extinction d'une note (10 ms) : sans elles, chaque note
/// commencerait et finirait par un clic.
const BORD: usize = 80;

/// L'amplitude d'une note, autour du repos (128) d'un échantillon non signé de 8 bits.
const AMPLITUDE: i32 = 90;

/// La mélodie de la voix, une note par demi-seconde : sa hauteur en hertz, et son numéro MIDI,
/// que `Jeu A/voix.mid` reprend.
const VOIX: [(u32, u8); 5] = [(392, 67), (440, 69), (494, 71), (523, 72), (494, 71)];

/// 8 000 Hz en flottant étendu de 80 bits, gros-boutiste, tel que le porte le morceau `COMM` d'un
/// AIFF : l'exposant 16 383 + 12, puis la mantisse 8 000 × 2⁵¹.
const FREQUENCE_AIFF: [u8; 10] = [0x40, 0x0B, 0xFA, 0, 0, 0, 0, 0, 0, 0];

/// La fin d'une piste MIDI : son delta nul, puis l'événement `FF 2F 00`.
const FIN_DE_PISTE: &[u8] = b"\x00\xff\x2f\x00";

/// Un ChordPro inventé, en UTF-8.
const PONT_DU_SOIR: &str = "\
{title: Pont du soir}
{comment: un exemple inventé pour l'essai}

[C]Sur le pont du [Am]soir on compte les [F]barques,
[G]trois qui montent, deux qui des[C]cendent.

{start_of_chorus}
[F]Le fleuve a son [G]temps, nous a[C]vons le nôtre,
[F]la rive at[G]tendra en[C]core.
{end_of_chorus}
";

/// Un texte inventé, en Latin-1 : `é` y est l'octet `E9`, que l'UTF-8 refuse devant un caractère
/// ASCII ; l'import le dit illisible.
const ANCIEN: &[u8] = b"Brouillon d'\xe9t\xe9, \xe0 reprendre.\r\n\
Id\xe9e : un pont plus court, et la fin en \xab douceur \xbb.\r\n";

/// Un fichier du dossier de l'essai : son chemin dans le dossier, ses octets.
struct Fichier {
    chemin: &'static str,
    octets: Vec<u8>,
}

/// Pourquoi le dossier ne s'écrit pas.
#[derive(Debug)]
enum Echec {
    /// Le dossier existe et n'est pas vide : rien n'y est écrit.
    NonVide,
    /// Le disque a refusé une lecture ou une écriture, sur ce chemin.
    Disque(PathBuf, io::Error),
}

impl fmt::Display for Echec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Echec::NonVide => write!(
                f,
                "Ce dossier existe et n'est pas vide : rien n'y est écrit."
            ),
            Echec::Disque(chemin, erreur) => {
                write!(f, "{} : le disque a refusé, {erreur}.", chemin.display())
            }
        }
    }
}

/// Les échantillons d'une suite de notes, `trames` chacune, non signés, 128 au repos : chaque note
/// une onde triangulaire de sa hauteur, en hertz, dont la phase se tient en entiers sur 32 bits,
/// et qui monte puis s'éteint en `BORD` trames.
fn notes(hauteurs: &[u32], trames: usize) -> Vec<u8> {
    let mut echantillons = Vec::with_capacity(hauteurs.len() * trames);
    for &hauteur in hauteurs {
        let pas = ((u64::from(hauteur) << 32) / u64::from(FREQUENCE)) as u32;
        let mut phase: u32 = 0;
        for rang in 0..trames {
            let haut = (phase >> 16) as i32;
            let triangle = if haut < 32_768 { haut } else { 65_535 - haut };
            let centre = 2 * triangle - 32_767;
            let bord = rang.min(trames - 1 - rang).min(BORD) as i32;
            let amplitude = AMPLITUDE * bord / BORD as i32;
            echantillons.push((128 + centre * amplitude / 32_767) as u8);
            phase = phase.wrapping_add(pas);
        }
    }
    echantillons
}

/// Les échantillons d'une batterie de `coups` coups, un par quart de seconde : chaque coup, un
/// bruit tiré d'un générateur congruentiel semé d'une constante, qui s'éteint en 50 ms ; un coup
/// sur deux plus fort.
fn batterie(coups: usize) -> Vec<u8> {
    const EXTINCTION: usize = 400;
    let mut etat: u32 = 2_026;
    let mut echantillons = Vec::with_capacity(coups * QUART_DE_SECONDE);
    for coup in 0..coups {
        let force = if coup % 2 == 0 { 100 } else { 60 };
        for rang in 0..QUART_DE_SECONDE {
            etat = etat.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let bruit = ((etat >> 16) & 0xFF) as i32 - 128;
            let amplitude = force * EXTINCTION.saturating_sub(rang) as i32 / EXTINCTION as i32;
            echantillons.push((128 + bruit * amplitude / 128) as u8);
        }
    }
    echantillons
}

/// Un WAV de `echantillons` : `RIFF`, `WAVE`, `fmt ` (PCM, mono, `FREQUENCE`, 8 bits), puis
/// `data`. Une trame par octet.
fn wav(echantillons: &[u8]) -> Vec<u8> {
    let donnees = echantillons.len() as u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend_from_slice(&(36 + donnees).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // le codage : PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // les canaux
    wav.extend_from_slice(&FREQUENCE.to_le_bytes());
    wav.extend_from_slice(&FREQUENCE.to_le_bytes()); // les octets d'une seconde
    wav.extend_from_slice(&1u16.to_le_bytes()); // l'alignement d'un bloc
    wav.extend_from_slice(&8u16.to_le_bytes()); // les bits d'un échantillon
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&donnees.to_le_bytes());
    wav.extend_from_slice(echantillons);
    wav
}

/// Un AIFF de `echantillons`, en nombre pair : `FORM`, `AIFF`, `COMM` (mono, 8 bits,
/// `FREQUENCE`), puis `SSND`, chaque échantillon signé.
fn aiff(echantillons: &[u8]) -> Vec<u8> {
    let trames = echantillons.len() as u32;
    let mut aiff = b"FORM".to_vec();
    aiff.extend_from_slice(&(46 + trames).to_be_bytes());
    aiff.extend_from_slice(b"AIFFCOMM");
    aiff.extend_from_slice(&18u32.to_be_bytes());
    aiff.extend_from_slice(&1u16.to_be_bytes()); // les canaux
    aiff.extend_from_slice(&trames.to_be_bytes());
    aiff.extend_from_slice(&8u16.to_be_bytes()); // les bits d'un échantillon
    aiff.extend_from_slice(&FREQUENCE_AIFF);
    aiff.extend_from_slice(b"SSND");
    aiff.extend_from_slice(&(8 + trames).to_be_bytes());
    aiff.extend_from_slice(&[0; 8]); // le décalage et la taille d'un bloc
    aiff.extend(echantillons.iter().map(|echantillon| echantillon ^ 0x80));
    aiff
}

/// Une boîte `ftyp` seule, de 24 octets : sa taille, `ftyp`, la marque majeure `M4A `, sa
/// version, puis les marques compatibles `M4A ` et `isom`. Sans `moov`, aucun son ne s'y lit.
fn boite_ftyp() -> Vec<u8> {
    let mut boite = 24u32.to_be_bytes().to_vec();
    boite.extend_from_slice(b"ftypM4A ");
    boite.extend_from_slice(&0x200u32.to_be_bytes());
    boite.extend_from_slice(b"M4A isom");
    boite
}

/// Un SMF 1 de deux pistes, 480 divisions à la noire : le tempo (120 à la noire) et la mesure
/// (4/4), puis la voix, chaque note de `VOIX` d'une noire, une demi-seconde, comme `voix.wav`.
fn voix_mid() -> Vec<u8> {
    let mut tempo = b"\x00\xff\x51\x03\x07\xa1\x20\x00\xff\x58\x04\x04\x02\x18\x08".to_vec();
    tempo.extend_from_slice(FIN_DE_PISTE);
    let mut voix = b"\x00\xff\x03\x04voix".to_vec();
    for (_, note) in VOIX {
        voix.extend_from_slice(&[0x00, 0x90, note, 0x50]);
        voix.extend_from_slice(&[0x83, 0x60, 0x80, note, 0x00]);
    }
    voix.extend_from_slice(FIN_DE_PISTE);
    let mut midi = b"MThd\x00\x00\x00\x06\x00\x01\x00\x02\x01\xe0".to_vec();
    for piste in [tempo, voix] {
        midi.extend_from_slice(b"MTrk");
        midi.extend_from_slice(&(piste.len() as u32).to_be_bytes());
        midi.extend_from_slice(&piste);
    }
    midi
}

/// Une archive ZIP vide : sa seule fin de répertoire central, aucune entrée, puis un commentaire.
fn archive_zip() -> Vec<u8> {
    let commentaire = b"Archive vide de l'essai.";
    let mut zip = b"PK\x05\x06".to_vec();
    zip.extend_from_slice(&[0; 16]); // les disques, les entrées et le répertoire central
    zip.extend_from_slice(&(commentaire.len() as u16).to_le_bytes());
    zip.extend_from_slice(commentaire);
    zip
}

/// Un PDF d'une page blanche, au format A4 : le catalogue, les pages, la page, puis la table des
/// positions de ses objets, calculées.
fn notice_pdf() -> Vec<u8> {
    let objets = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] >>",
    ];
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut positions = Vec::new();
    for (numero, objet) in (1..).zip(objets) {
        positions.push(pdf.len());
        pdf.extend_from_slice(format!("{numero} 0 obj\n{objet}\nendobj\n").as_bytes());
    }
    let table = pdf.len();
    let mut fin = format!("xref\n0 {}\n0000000000 65535 f \n", objets.len() + 1);
    for position in positions {
        fin.push_str(&format!("{position:010} 00000 n \n"));
    }
    fin.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n",
        objets.len() + 1
    ));
    pdf.extend_from_slice(fin.as_bytes());
    pdf
}

/// Les quinze fichiers du dossier de l'essai, dans l'ordre de leurs chemins, celui où la source
/// sur fichiers les range.
fn fichiers() -> Vec<Fichier> {
    let fichier = |chemin, octets| Fichier { chemin, octets };
    let demo_1 = wav(&notes(&[262, 330, 392, 523], DEMI_SECONDE));
    let voix: Vec<u32> = VOIX.iter().map(|(hauteur, _)| *hauteur).collect();
    vec![
        fichier("Divers/archive.zip", archive_zip()),
        fichier("Divers/notice.pdf", notice_pdf()),
        fichier("Démos/Copie de Démo 1.wav", demo_1.clone()),
        fichier("Démos/Démo 1.wav", demo_1),
        fichier(
            "Démos/Démo 2.wav",
            wav(&notes(&[523, 440, 392, 330, 294, 262], DEMI_SECONDE)),
        ),
        fichier("Démos/Démo d'hiver 2 - 01_06_2015 18.42.m4a", boite_ftyp()),
        fichier("Démos/Pont.aiff", aiff(&notes(&[349, 440], DEMI_SECONDE))),
        fichier(
            "Générées/Boucle 1.wav",
            wav(&notes(&[220, 277, 330, 277], QUART_DE_SECONDE)),
        ),
        fichier(
            "Générées/Boucle 2.wav",
            wav(&notes(&[165, 196, 247, 196, 165, 147], QUART_DE_SECONDE)),
        ),
        fichier(
            "Jeu A/basse.wav",
            wav(&notes(&[131, 98, 110, 87, 131], DEMI_SECONDE)),
        ),
        fichier("Jeu A/batterie.wav", wav(&batterie(10))),
        fichier("Jeu A/voix.mid", voix_mid()),
        fichier("Jeu A/voix.wav", wav(&notes(&voix, DEMI_SECONDE))),
        fichier("Textes/Ancien.txt", ANCIEN.to_vec()),
        fichier("Textes/Pont du soir.cho", PONT_DU_SOIR.as_bytes().to_vec()),
    ]
}

/// Écrit les fichiers de l'essai dans `dossier`, créé au besoin avec ses parents, et les rend.
/// Un dossier qui existe et n'est pas vide, ne porterait-il qu'un dossier vide : `Echec::NonVide`,
/// et rien ne s'écrit. Chaque fichier se crée neuf (`File::create_new`) : il n'en remplace aucun.
fn ecrire_le_dossier(dossier: &Path) -> Result<Vec<Fichier>, Echec> {
    match fs::read_dir(dossier) {
        Ok(mut entrees) => {
            if entrees.next().is_some() {
                return Err(Echec::NonVide);
            }
        }
        Err(erreur) if erreur.kind() == io::ErrorKind::NotFound => {}
        Err(erreur) => return Err(Echec::Disque(dossier.to_path_buf(), erreur)),
    }
    let fichiers = fichiers();
    for fichier in &fichiers {
        let chemin = dossier.join(fichier.chemin);
        let refus = |erreur| Echec::Disque(chemin.clone(), erreur);
        if let Some(parent) = chemin.parent() {
            fs::create_dir_all(parent).map_err(refus)?;
        }
        File::create_new(&chemin)
            .and_then(|mut ecrit| ecrit.write_all(&fichier.octets))
            .map_err(refus)?;
    }
    Ok(fichiers)
}

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [dossier] = arguments.as_slice() else {
        eprintln!("Usage : dossier_a_verser <dossier>");
        return ExitCode::from(64);
    };
    let dossier = Path::new(dossier);
    match ecrire_le_dossier(dossier) {
        Ok(ecrits) => {
            println!(
                "{} fichiers écrits dans {} :",
                ecrits.len(),
                dossier.display()
            );
            for fichier in &ecrits {
                println!("  {} ({} octets)", fichier.chemin, fichier.octets.len());
            }
            ExitCode::SUCCESS
        }
        Err(echec) => {
            eprintln!("{echec}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "../tests/commun/mod.rs"]
mod commun;

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::PathBuf;

    use commandes::{
        Captation, CaptationVue, CloreLImport, Compte, Declaration, DeclarationDUnDossier,
        FaitsDUneCaptation, Issue, JeuAVerser, NatureDuFichier, OrigineADeclarer, OrigineDeclaree,
        OuvrirLImport, Sorte, TypeDeStem, TypeVu, VerserUnFichier, VerserUnePriseEnStems,
    };
    use noyau::donnees::entete;
    use noyau::donnees::gestes::Appareil;
    use services::{Alea, Contexte, Services};
    use stockage::source::SourceSurFichiers;
    use stockage::{FondsSurFichiers, RacineDesDonnees, empreinte};

    use super::{Echec, Fichier, PONT_DU_SOIR, ecrire_le_dossier, fichiers};
    use crate::commun::{HEURE, dossier_jetable, empreintes};

    /// La place libre que le test déclare : bien plus que le dossier.
    const PLACE_LIBRE: u64 = 1 << 40;

    /// Le générateur que l'essai déclare pour `Générées`.
    const GENERATEUR: &str = "Atelier inventé";

    /// L'aléa du test : à chaque tirage, son rang, compté de 1, en gros-boutiste, dans les
    /// derniers octets ; le reste, 0. Chaque identifiant tiré est distinct.
    struct AleaDuTest(u64);

    impl Alea for AleaDuTest {
        fn remplir(&mut self, octets: &mut [u8]) {
            self.0 += 1;
            let rang = self.0.to_be_bytes();
            let n = octets.len().min(rang.len());
            octets.fill(0);
            let debut = octets.len() - n;
            octets[debut..].copy_from_slice(&rang[rang.len() - n..]);
        }
    }

    /// Les octets du fichier `chemin` du dossier de l'essai.
    fn octets_de<'f>(fichiers: &'f [Fichier], chemin: &str) -> &'f [u8] {
        &fichiers
            .iter()
            .find(|fichier| fichier.chemin == chemin)
            .unwrap_or_else(|| panic!("le dossier de l'essai n'a pas « {chemin} »"))
            .octets
    }

    /// L'empreinte de chaque fichier de `fichiers`, par chemin relatif, comme `empreintes`.
    fn empreintes_de(fichiers: &[Fichier]) -> BTreeMap<PathBuf, String> {
        fichiers
            .iter()
            .map(|fichier| (PathBuf::from(fichier.chemin), empreinte(&fichier.octets)))
            .collect()
    }

    /// Le compte du rapport de `fichiers` fichiers et `octets` octets.
    fn compte(fichiers: u64, octets: u64) -> Compte {
        Compte { fichiers, octets }
    }

    /// Ce que la vue montre d'un stem : son type, sa durée, et les noms et les faits de son MIDI.
    type StemDeLaVue<'v> = (
        &'v TypeVu,
        Option<u64>,
        Option<(&'v [String], &'v FaitsDUneCaptation)>,
    );

    /// Le dossier engendré se lit tel quel : chaque fichier à ses octets. Inspecté par les
    /// services, sur la source sur fichiers, il dit chaque fichier par sa nature, et seul `Jeu A`
    /// propose un jeu de stems. Importé, `Jeu A` déclaré jeu de stems et `Générées` « générée par
    /// Atelier inventé », chaque unité comme l'interface la conduit : `voix.mid` est le MIDI du
    /// stem `voix` ; le contenu de `Démo 1.wav` se verse une fois, par sa copie, rangée avant lui,
    /// et `Démo 1.wav` se dédoublonne ; le rapport compte un dédoublonné, un illisible, deux
    /// ignorés. Puis chaque idée née se lit sans texte, par le premier nom vu de sa captation, avec
    /// ses faits : les durées distinctes de `Démos` et de `Générées`, celles des stems égales,
    /// `Pont.aiff` et le `.m4a` leur seul format ; `Ancien.txt` se relit illisible, le ChordPro tel
    /// quel.
    #[test]
    fn le_dossier_de_l_essai_tient_ses_attentes() {
        let jetable = dossier_jetable("essai-installe");
        let dossier = jetable.join("Dossier à verser");
        let attendus = fichiers();
        let ecrits = ecrire_le_dossier(&dossier).expect("le dossier de l'essai s'écrit");
        assert_eq!(ecrits.len(), 15);
        assert_eq!(empreintes(&dossier), empreintes_de(&attendus));
        let taille = |chemin: &str| octets_de(&attendus, chemin).len() as u64;

        // Les règles du noyau, sur les octets écrits : les durées distinctes (balayage Q8), et le
        // texte en Latin-1 illisible.
        let trames = |chemin: &str| {
            entete::faits_wav(octets_de(&attendus, chemin), taille(chemin))
                .unwrap_or_else(|| panic!("« {chemin} » est un WAV lisible"))
                .trames
        };
        assert_ne!(trames("Démos/Démo 1.wav"), trames("Démos/Démo 2.wav"));
        assert_ne!(
            trames("Générées/Boucle 1.wav"),
            trames("Générées/Boucle 2.wav")
        );
        assert_eq!(trames("Jeu A/voix.wav"), trames("Jeu A/basse.wav"));
        assert_eq!(trames("Jeu A/voix.wav"), trames("Jeu A/batterie.wav"));
        assert_eq!(
            entete::decoder_le_texte(octets_de(&attendus, "Textes/Ancien.txt")),
            None
        );

        let racine = RacineDesDonnees::ouvrir(&jetable.join("donnees"))
            .expect("la racine des données s'ouvre");
        let mut services = Services::new(
            FondsSurFichiers::ouvrir(&racine).expect("le fonds s'ouvre"),
            racine.captations(),
            Appareil::Etabli,
        );
        let source = SourceSurFichiers::parcourir(&dossier).expect("le dossier se parcourt");
        let mut alea = AleaDuTest(0);
        let mut contexte = Contexte {
            heure: HEURE,
            alea: &mut alea,
        };

        // L'inspection : chaque fichier par sa nature, aucun connu ; seul `Jeu A` propose un jeu.
        let inspection = services
            .inspecter(&source, PLACE_LIBRE)
            .expect("le dossier s'inspecte");
        let audio = |format: &str| NatureDuFichier::Audio {
            format: format.to_string(),
        };
        let texte = |format: &str| NatureDuFichier::Texte {
            format: format.to_string(),
        };
        let natures: BTreeMap<&str, NatureDuFichier> = inspection
            .fichiers
            .iter()
            .map(|fichier| {
                assert!(!fichier.connu);
                let chemin = fichier.chemin.as_deref().expect("un nom en UTF-8");
                (chemin, fichier.nature.clone())
            })
            .collect();
        assert_eq!(
            natures,
            BTreeMap::from([
                ("Divers/archive.zip", NatureDuFichier::Ignore),
                ("Divers/notice.pdf", NatureDuFichier::Ignore),
                ("Démos/Copie de Démo 1.wav", audio("wav")),
                ("Démos/Démo 1.wav", audio("wav")),
                ("Démos/Démo 2.wav", audio("wav")),
                ("Démos/Démo d'hiver 2 - 01_06_2015 18.42.m4a", audio("m4a")),
                ("Démos/Pont.aiff", audio("aiff")),
                ("Générées/Boucle 1.wav", audio("wav")),
                ("Générées/Boucle 2.wav", audio("wav")),
                ("Jeu A/basse.wav", audio("wav")),
                ("Jeu A/batterie.wav", audio("wav")),
                ("Jeu A/voix.mid", NatureDuFichier::Midi),
                ("Jeu A/voix.wav", audio("wav")),
                ("Textes/Ancien.txt", texte("brut")),
                ("Textes/Pont du soir.cho", texte("chordpro")),
            ])
        );
        let dossiers: Vec<(&str, u64, bool)> = inspection
            .dossiers
            .iter()
            .map(|d| (d.chemin.as_str(), d.audio, d.jeu_propose))
            .collect();
        assert_eq!(
            dossiers,
            vec![
                ("", 0, false),
                ("Divers", 0, false),
                ("Démos", 5, false),
                ("Générées", 2, false),
                ("Jeu A", 3, true),
                ("Textes", 0, false),
            ]
        );
        let ignores = taille("Divers/archive.zip") + taille("Divers/notice.pdf");
        let vus: u64 = attendus.iter().map(|f| f.octets.len() as u64).sum();
        assert_eq!(inspection.a_verser, vus - ignores);
        assert_eq!(inspection.manque, None);

        // L'ouverture : `Jeu A` déclaré jeu de stems, `voix.mid` parmi ses fichiers, puisqu'il
        // accompagne le stem `voix` ; `Générées` déclaré « générée par Atelier inventé ».
        let rang_de = |chemin: &str| {
            inspection
                .fichiers
                .iter()
                .find(|fichier| fichier.chemin.as_deref() == Some(chemin))
                .unwrap_or_else(|| panic!("l'inspection a vu « {chemin} »"))
                .rang
        };
        let chemin_de = |rang: u64| {
            inspection
                .fichiers
                .iter()
                .find(|fichier| fichier.rang == rang)
                .and_then(|fichier| fichier.chemin.clone())
                .unwrap_or_else(|| panic!("l'inspection a vu le fichier n° {rang}"))
        };
        let declarer =
            |chemin: &str, stems: bool, origine: OrigineADeclarer| DeclarationDUnDossier {
                chemin: chemin.to_string(),
                declaration: Declaration { stems, origine },
            };
        let ouvert = services
            .ouvrir_l_import(
                &source,
                &OuvrirLImport {
                    declarations: vec![
                        declarer("Jeu A", true, OrigineADeclarer::Aucune),
                        declarer(
                            "Générées",
                            false,
                            OrigineADeclarer::Generee {
                                nom: GENERATEUR.to_string(),
                            },
                        ),
                    ],
                    decalage_minutes: 0,
                },
                PLACE_LIBRE,
                &mut contexte,
            )
            .expect("l'import s'ouvre");
        let mut du_jeu = [
            "Jeu A/basse.wav",
            "Jeu A/batterie.wav",
            "Jeu A/voix.mid",
            "Jeu A/voix.wav",
        ]
        .map(rang_de)
        .to_vec();
        du_jeu.sort_unstable();
        assert_eq!(
            ouvert.jeux,
            vec![JeuAVerser {
                dossier: "Jeu A".to_string(),
                rangs: du_jeu,
            }]
        );

        // Chaque fichier, puis le jeu, puis la clôture, comme l'interface les conduit.
        let mut issues: BTreeMap<String, Issue> = BTreeMap::new();
        let a_verser: Vec<u64> = ouvert
            .rangs
            .iter()
            .chain(ouvert.jeux.iter().flat_map(|jeu| jeu.rangs.iter()))
            .copied()
            .collect();
        for rang in a_verser {
            let verse = services
                .verser_un_fichier(
                    &source,
                    &VerserUnFichier {
                        import: ouvert.import.clone(),
                        rang,
                        decalage_minutes: 0,
                    },
                    &mut contexte,
                )
                .unwrap_or_else(|refus| panic!("le fichier n° {rang} ne se verse pas : {refus:?}"));
            issues.insert(chemin_de(rang), verse.issue);
        }
        services
            .verser_une_prise_en_stems(
                &source,
                &VerserUnePriseEnStems {
                    import: ouvert.import.clone(),
                    dossier: "Jeu A".to_string(),
                    decalage_minutes: 0,
                },
                &mut contexte,
            )
            .expect("le jeu de stems se verse");
        let issue = |chemin: &str, issue: Issue| (chemin.to_string(), issue);
        assert_eq!(
            issues,
            BTreeMap::from([
                issue("Démos/Copie de Démo 1.wav", Issue::Verse),
                issue("Démos/Démo 1.wav", Issue::Dedoublonne),
                issue("Démos/Démo 2.wav", Issue::Verse),
                issue("Démos/Démo d'hiver 2 - 01_06_2015 18.42.m4a", Issue::Verse),
                issue("Démos/Pont.aiff", Issue::Verse),
                issue("Générées/Boucle 1.wav", Issue::Verse),
                issue("Générées/Boucle 2.wav", Issue::Verse),
                issue("Jeu A/basse.wav", Issue::Stem),
                issue("Jeu A/batterie.wav", Issue::Stem),
                issue("Jeu A/voix.mid", Issue::Stem),
                issue("Jeu A/voix.wav", Issue::Stem),
                issue("Textes/Ancien.txt", Issue::Verse),
                issue("Textes/Pont du soir.cho", Issue::Verse),
            ])
        );
        let clos = services
            .clore_l_import(
                &source,
                &CloreLImport {
                    import: ouvert.import.clone(),
                    decalage_minutes: 0,
                },
                &mut contexte,
            )
            .expect("l'import se clôt");

        // Le rapport : un dédoublonné, un illisible, deux ignorés ; les deux boucles générées.
        let rapport = &clos.rapport;
        let dedoublonne = taille("Démos/Démo 1.wav");
        assert_eq!(rapport.vus, compte(15, vus));
        assert_eq!(rapport.verses, compte(12, vus - ignores - dedoublonne));
        assert_eq!(rapport.dedoublonnes, compte(1, dedoublonne));
        assert_eq!(rapport.illisibles, compte(1, taille("Textes/Ancien.txt")));
        assert_eq!(rapport.ignores, compte(2, ignores));
        assert_eq!(rapport.sans_nom, compte(0, 0));
        assert_eq!(rapport.origines_changees, 2);
        assert!(rapport.fichiers_sans_nom.is_empty());

        // Les idées nées : neuf, chacune sans texte, une captation chacune, nommée par son premier
        // nom vu.
        let idees = services.idees().expect("les idées se lisent");
        let mut vues: BTreeMap<String, CaptationVue> = BTreeMap::new();
        for idee in &idees {
            let vue = services.vue_d_une_idee(idee).expect("l'idée se lit");
            assert_eq!(vue.texte, None);
            let [captation] = vue.captations_vues.as_slice() else {
                panic!("l'idée a une captation : {:?}", vue.captations_vues);
            };
            vues.insert(captation.noms[0].clone(), captation.clone());
        }
        assert_eq!(
            vues.keys().map(String::as_str).collect::<BTreeSet<_>>(),
            BTreeSet::from([
                "Démos/Copie de Démo 1.wav",
                "Démos/Démo 2.wav",
                "Démos/Démo d'hiver 2 - 01_06_2015 18.42.m4a",
                "Démos/Pont.aiff",
                "Générées/Boucle 1.wav",
                "Générées/Boucle 2.wav",
                "Jeu A",
                "Textes/Ancien.txt",
                "Textes/Pont du soir.cho",
            ])
        );
        let rien = FaitsDUneCaptation {
            format: None,
            duree_ms: None,
            codage: None,
            canaux: None,
            frequence: None,
            bits: None,
            division: None,
        };
        let du_wav = |duree_ms: u64| FaitsDUneCaptation {
            format: Some("wav".to_string()),
            duree_ms: Some(duree_ms),
            codage: Some(1),
            canaux: Some(1),
            frequence: Some(8_000),
            bits: Some(8),
            division: None,
        };
        let du_format = |format: &str| FaitsDUneCaptation {
            format: Some(format.to_string()),
            ..rien.clone()
        };

        // `Démos` : deux durées ; le contenu de `Démo 1.wav` porte ses deux noms.
        assert_eq!(
            vues["Démos/Copie de Démo 1.wav"].noms,
            ["Démos/Copie de Démo 1.wav", "Démos/Démo 1.wav"]
        );
        assert_eq!(vues["Démos/Copie de Démo 1.wav"].faits, du_wav(2_000));
        assert_eq!(vues["Démos/Démo 2.wav"].faits, du_wav(3_000));
        assert_eq!(
            vues["Démos/Démo d'hiver 2 - 01_06_2015 18.42.m4a"].faits,
            du_format("m4a")
        );
        assert_eq!(vues["Démos/Pont.aiff"].faits, du_format("aiff"));
        assert_eq!(vues["Démos/Pont.aiff"].origine, OrigineDeclaree::Aucune);
        for prise in [
            "Démos/Démo d'hiver 2 - 01_06_2015 18.42.m4a",
            "Démos/Pont.aiff",
        ] {
            assert_eq!(vues[prise].captation.sorte, Sorte::Prise);
        }

        // `Générées` : deux durées, chacune générée par l'atelier déclaré.
        let generee = OrigineDeclaree::Generee {
            noms: vec![GENERATEUR.to_string()],
        };
        assert_eq!(vues["Générées/Boucle 1.wav"].faits, du_wav(1_000));
        assert_eq!(vues["Générées/Boucle 2.wav"].faits, du_wav(1_500));
        assert_eq!(vues["Générées/Boucle 1.wav"].origine, generee);
        assert_eq!(vues["Générées/Boucle 2.wav"].origine, generee);

        // Les textes : `Ancien.txt` sans fait, relu illisible ; le ChordPro relu tel quel.
        assert_eq!(vues["Textes/Ancien.txt"].faits, rien);
        assert_eq!(vues["Textes/Pont du soir.cho"].faits, du_format("chordpro"));
        let relu = |nom: &str| {
            services
                .lire_un_texte_verse(&Captation {
                    sorte: Sorte::TexteVerse,
                    empreinte: vues[nom].captation.empreinte.clone(),
                })
                .expect("le texte versé se relit")
                .texte
        };
        assert_eq!(relu("Textes/Ancien.txt"), None);
        assert_eq!(
            relu("Textes/Pont du soir.cho").as_deref(),
            Some(PONT_DU_SOIR)
        );

        // La prise en stems : trois stems de deux secondes et demie, leur type proposé d'après
        // leur nom ; `voix.mid`, le MIDI du stem `voix`, ses faits lus.
        let stems: BTreeMap<&str, StemDeLaVue<'_>> = vues["Jeu A"]
            .stems
            .iter()
            .map(|stem| {
                assert_eq!(stem.faits.format.as_deref(), Some("wav"));
                let midi = stem
                    .midi
                    .as_ref()
                    .map(|midi| (midi.noms.as_slice(), &midi.faits));
                (
                    stem.noms[0].as_str(),
                    (&stem.type_de_stem, stem.faits.duree_ms, midi),
                )
            })
            .collect();
        let du_midi = FaitsDUneCaptation {
            format: Some("smf1".to_string()),
            division: Some(480),
            ..rien.clone()
        };
        let midi_de_la_voix = ["Jeu A/voix.mid".to_string()];
        assert_eq!(
            stems,
            BTreeMap::from([
                (
                    "Jeu A/basse.wav",
                    (&TypeVu::Propose(TypeDeStem::Basse), Some(2_500), None)
                ),
                (
                    "Jeu A/batterie.wav",
                    (&TypeVu::Propose(TypeDeStem::Batterie), Some(2_500), None)
                ),
                (
                    "Jeu A/voix.wav",
                    (
                        &TypeVu::Propose(TypeDeStem::Voix),
                        Some(2_500),
                        Some((midi_de_la_voix.as_slice(), &du_midi))
                    )
                ),
            ])
        );
    }

    /// Un dossier qui existe et n'est pas vide est refusé, et rien n'y change : un fichier
    /// étranger, un dossier déjà engendré, un dossier qui ne porte qu'un dossier vide.
    #[test]
    fn un_dossier_qui_existe_et_n_est_pas_vide_est_refuse() {
        let jetable = dossier_jetable("essai-installe-refus");

        let occupe = jetable.join("occupé");
        fs::create_dir_all(&occupe).expect("le dossier occupé se crée");
        fs::write(occupe.join("déjà là.txt"), b"rien").expect("le fichier étranger s'écrit");
        let avant = empreintes(&occupe);
        assert!(matches!(ecrire_le_dossier(&occupe), Err(Echec::NonVide)));
        assert_eq!(empreintes(&occupe), avant);

        let engendre = jetable.join("engendré");
        ecrire_le_dossier(&engendre).expect("le dossier de l'essai s'écrit");
        let avant = empreintes(&engendre);
        assert!(matches!(ecrire_le_dossier(&engendre), Err(Echec::NonVide)));
        assert_eq!(empreintes(&engendre), avant);

        let avec_un_dossier = jetable.join("avec un dossier");
        fs::create_dir_all(avec_un_dossier.join("vide")).expect("le dossier vide se crée");
        assert!(matches!(
            ecrire_le_dossier(&avec_un_dossier),
            Err(Echec::NonVide)
        ));
        assert!(empreintes(&avec_un_dossier).is_empty());
    }

    /// Un dossier vide qui existe se remplit des quinze fichiers.
    #[test]
    fn un_dossier_vide_qui_existe_se_remplit() {
        let vide = dossier_jetable("essai-installe-vide");
        ecrire_le_dossier(&vide).expect("un dossier vide se remplit");
        assert_eq!(empreintes(&vide), empreintes_de(&fichiers()));
    }
}
