# 70 — Qualité et vérification

Une conception ne vaut que si l'on peut vérifier qu'elle est tenue. Ce document dit
**comment** : quels tests, à quel étage, contre quels invariants, et ce qui reste à
vérifier à l'œil sur l'appareil.

---

## 1. La stratégie

```mermaid
flowchart TB
  A["Contrôles à l'œil, sur l'appareil<br/>lisibilité au lutrin · latence du stylet · capture en 3 s"]
  B["Bout en bout — construction navigateur<br/>3 profils : établi · carnet · lutrin"]
  C["Rendus — empreintes et pixels<br/>pages, portée, diagrammes, mode encre, PDF"]
  D["Intégration — adaptateurs<br/>documents, captations, synchro à 3 répliques, passerelle"]
  E["Noyau — unitaires, par propriétés, par mutation<br/>temps, hauteurs, matériau effectif, théorie, diagnostics, pistes, règles des données"]
  F["Bancs — mesurés, pas réussis<br/>analyseurs · pistes génératives"]
  A --- B --- C --- D --- E
  F -.-> D
```

| Étage | Outil | Volume visé | Ce qu'il protège |
|---|---|---|---|
| **Noyau** | `cargo test`, tests par propriétés, `cargo-mutants` | La masse des tests ; rapides, sans interface | La musique : transposition, matériau effectif, prosodie, diagnostics, validation des pistes ; dès INC-1, les règles qui décident des données (plus bas) |
| **Intégration** | `cargo test` sur les adaptateurs, avec un nœud de test | Ciblé | Documents, captations, synchronisation, passerelle |
| **Rendus** | Empreintes SVG, rastérisation, comparaison de pixels ; le PDF contre ses pages SVG | Une fois par composant de rendu | Déterminisme, mode encre, pagination ; un PDF qui coïncide avec sa page (H09) |
| **Bout en bout** | Rust, par WebDriver, sur la construction navigateur de l'interface ; axe-core | Un parcours par situation S1 à S5 | Les parcours de Sacha, l'accessibilité |
| **Bancs** | mir_eval (Python, dans le conteneur d'analyse), banc maison pour les pistes | Exécutés à la demande et avant toute entrée d'analyseur ou de modèle | La qualité des propositions ; leurs chiffres alimentent les confiances affichées |
| **À l'œil** | Une liste de contrôle datée | À chaque version qui touche l'affichage, la capture ou le stockage | Ce qu'aucune machine ne mesure : confort, lisibilité au soleil |

Les **tests par propriétés** sont centraux : la musique se prête aux invariants
(« transposer de +n puis de −n rend l'original », « la somme des durées des occurrences
est la durée du morceau »). Ils trouvent les cas qu'on n'avait pas imaginés.

Le **test de mutation** vérifie que les tests vérifient : `cargo-mutants` altère le noyau
(un signe, une borne, un retour), et chaque mutation qui survit à la suite est un test qui
manque. La méthode l'exige dès qu'il y a une logique de domaine
([M-0001](modele/decisions/M-0001-ecosysteme-des-applications-personnelles.md)) ; ici,
c'est le noyau ([ADR-019](adr/adr-019-rust-et-python.md)).

**Les règles qui décident des données s'écrivent dans le noyau**, en fonctions pures : un
adaptateur leur donne ce qu'il a lu, elles rendent ce qu'il faut faire, et il l'applique sans
rien décider lui-même. L'heure et l'aléa, dont un identifiant a besoin, leur arrivent en
arguments, comme la date du cahier des tables. La mutation les éprouve donc, comme la
théorie. En INC-1 :

| Règle | Ce que décide le noyau | Lot d'INC-1 | Éprouvée par |
|---|---|---|---|
| Aucune captation n'est évincée avant l'accusé de réception du nœud | Ce qui reste à envoyer, et ce qu'un appareil peut évincer : jamais une captation que le nœud n'a pas accusée, ni une que la règle de l'appareil garde ([§ 31 · 6.2](31-persistance-et-synchronisation.md#62-ce-quun-appareil-garde)) | 3 | I15 ; [SYN-04](20-sfd/29-socle-donnees-appareils.md#syn-04--acheminer-les-captations) · 1 et 4 ; le test 5 du [§ 31 · 10](31-persistance-et-synchronisation.md#10-les-tests-qui-verrouillent-ce-document) |
| Un import rejoué ne crée aucun doublon | Ce qu'un import ajoute, au vu des empreintes que le fonds connaît à son ouverture : un contenu connu ne prend un rôle nouveau, stem d'un jeu ou origine déclarée, que par une déclaration, et n'ajoute sinon que ses noms d'origine nouveaux et, à une prise en stems, le MIDI nouveau d'un stem ; le même dossier, rejoué à déclarations égales, n'ajoute que son rapport ([§ 31 · 6.1](31-persistance-et-synchronisation.md#61-adressage-par-contenu)) ; l'inspection repropose, sans les appliquer, les déclarations d'un import précédent, pour chaque chemin relatif de dossier la déclaration entière de l'import le plus récent qui l'a déclaré (`lecture::dernieres_declarations`) | 1 | [CAP-03](20-sfd/21-capter-et-organiser.md#cap-03--importer-un-fonds-existant) · 1, 2 et 7 ; la reproposition, par la suite des commandes (`les_noms_poses_par_un_import`) |
| Les faits d'un fichier versé | Ce qu'est un fichier que l'import rencontre, audio, MIDI, texte ou ignoré, par la table fermée des signatures, puis des extensions ; les faits lus de l'en-tête d'un WAV (codage, canaux, fréquence, bits, durée) et d'un MIDI (format, division) ; un texte lisible, en UTF-8 ou en UTF-16 avec sa marque ; un fichier illisible, versé sans aucun fait, son format compris ; l'empreinte d'un fichier, calculée par tronçons ([§ 30 · 9.2](30-modele-de-domaine.md#92-prises-photos-et-analyses) ; [ADR-024](adr/adr-024-import-d-un-fonds.md)) | 1 | [CAP-03](20-sfd/21-capter-et-organiser.md#cap-03--importer-un-fonds-existant) · 11 et 12 ; par leurs tests au noyau (`crates/noyau/tests/signature.rs`, `entete.rs`) |
| L'import d'un fonds | La place libre : on verse si la taille à verser, plus deux fois le poids du fichier complet du fonds, plus 4 096 octets par fichier, tient dans la place offerte, et le refus dit ce qui manque en Go décimaux, à une décimale ; l'origine la plus forte d'un contenu, et ce qu'une déclaration y ajoute ; le premier nom vu ; la portée d'une déclaration, par segments entiers ; le type proposé d'un stem ; le MIDI d'un stem ; le jeu proposé ; la durée d'une prise en stems ; le manifeste et le rapport d'import, à l'octet, et les comptes du rapport ; les opérations nommées de l'import ([§ 30 · 9.2](30-modele-de-domaine.md#92-prises-photos-et-analyses) ; [§ 31 · 2](31-persistance-et-synchronisation.md#2-les-documents)) | 1 | [CAP-03](20-sfd/21-capter-et-organiser.md#cap-03--importer-un-fonds-existant) · 1, 7 à 10 et 13 ; le test 11 du [§ 31 · 10](31-persistance-et-synchronisation.md#10-les-tests-qui-verrouillent-ce-document) |
| Le relevé des conflits | Quelles valeurs concurrentes d'un même champ, lues à la synchronisation, sont relevées pour être présentées « à trancher » ([§ 31 · 5](31-persistance-et-synchronisation.md#5-les-conflits)) | 3 | I11 ; le test 3 du [§ 31 · 10](31-persistance-et-synchronisation.md#10-les-tests-qui-verrouillent-ce-document) |
| Les gestes du fonds | Regrouper, relier et délier, retirer et rétablir, annuler le dernier geste de tri ; la clé d'un lien, l'état « reliée » d'une idée, sa durée | 1 | [CAP-02](20-sfd/21-capter-et-organiser.md#cap-02--trier-la-boîte-didées), [CAP-07](20-sfd/21-capter-et-organiser.md#cap-07--voir-le-fonds) ; I28 |
| Les requêtes du fonds | Le repli d'un texte et les mots cherchés ; les jours civils et les bornes d'une période ; ce qu'une requête trouve, son assiette et ses parts « sans … » ; l'index des idées interrogées ; la forme d'une requête enregistrée et son rangement ; le journal rangé, l'heure de chacune de ses entrées et son empreinte | 1 | [CAP-06](20-sfd/21-capter-et-organiser.md#cap-06--interroger-le-fonds) · 7 à 10 ; I01, I09, I13 ; le journal, par ses tests au noyau (`crates/noyau/tests/journal.rs`) |
| Le stockage des documents | Quelle lignée l'emporte, quand une version de schéma oblige à lire sans écrire, quels fichiers une compaction retire, l'écriture de la teneur | 1 ; la lignée, de bout en bout, au lot 4 | Les tests 8 à 11, 13 et 14 du [§ 31 · 10](31-persistance-et-synchronisation.md#10-les-tests-qui-verrouillent-ce-document) ; la règle de la lignée, sur des lignées que le test écrit ; au lot 4, avec le miroir, le test 12 et I12 |

**La mutation suit le noyau.** Le module qui porte l'une de ces règles entre dans
`.cargo/mutants.toml` dans la PR qui l'écrit, et chacun de ses fichiers de tests rejoint la
liste des tests que rejoue chaque mutant. Les deux passages de mutation, celui d'une PR et
celui de chaque lundi, ont un délai de deux fois le plus long passage complet mesuré à froid :
la PR qui étend le périmètre remesure ce passage, et relève les deux délais si sa mesure est
plus longue ; un délai ne baisse pas. Faute d'un passage à froid mesuré sur le périmètre
étendu, le plus long passage complet mesuré à chaud en tient lieu, à remesurer au premier
passage à froid.

---

## 2. Les trois profils d'appareil en test

| Profil | Viewport | Particularités simulées |
|---|---|---|
| **Établi** | 1440 × 900, souris et clavier | Raccourcis, focus visible |
| **Carnet** | 390 × 844, tactile | Hors ligne, micro simulé par un fichier, stockage limité |
| **Lutrin** | 1404 × 1872, tactile | **Niveaux de gris forcés, mouvement réduit**, aucune horloge permise, zones tactiles ≥ 12 mm |

Le **profil lutrin** est celui de la Note Air 2 Plus, la tablette à encre du lutrin : un
écran de 10,3 pouces, 1404 × 1872, environ 227 ppi, Android 11, un haut-parleur. À cette
densité, une zone tactile de 12 mm mesure environ 107 pixels. Le haut-parleur permet
l'écoute au lutrin, sans curseur animé
([arbitrage A19](90-questions-ouvertes.md#les-arbitrages-pris-dans-cette-conception)) ;
elle se contrôle sur l'appareil (§ 7).

Les parcours de bout en bout tournent sur la **construction navigateur** de l'interface : le
même code Leptos que dans les applications, sans Tauri
([ADR-020](adr/adr-020-leptos-et-tauri.md)). Ses commandes y sont servies par les mêmes
services d'application, sur des adaptateurs `Documents` et `Captations` en mémoire
([ADR-022](adr/adr-022-documents-cote-natif.md)) : un parcours y fait ce que fait Sacha, sans
fichier ni réseau. Une même suite de tests des commandes passe sur l'adaptateur `Documents`
en mémoire et sur celui des fichiers, pour que les deux disent la même chose. Ce que la
construction navigateur ne couvre pas — les fichiers de l'application, la synchronisation et
la clé épinglée, le module Kotlin, la WebView réelle et sa CSP — se vérifie sur les
constructions Windows et Android (H10) et à l'œil, sur l'appareil (§ 7).

**Jusqu'à la ligne 5 des portes** ([§ 8](#8-les-portes-de-ci)), un critère qui dit ce
qu'affiche l'interface s'éprouve en deux parts. La vue d'abord : la suite des tests des
commandes vérifie, en natif, ce que rend la commande (le nombre d'idées non reliées,
l'assiette, le bandeau d'un refus, aucun compteur d'ancienneté). L'affichage ensuite : le
contrôle statique de l'interface, celui d'I31 ([§ 3](#3-les-invariants-et-leurs-tests)), qui
refuse entre autres un `inner_html` hors du SVG du noyau et un attribut `style`, puis le
contrôle à l'œil « L'interface dans l'application installée » (§ 7), qui
saisit les textes piégés d'I31 dans une idée, dans une étiquette et dans le nom d'une requête
enregistrée. La mesure « en moins d'une seconde » de
[CAP-06](20-sfd/21-capter-et-organiser.md#cap-06--interroger-le-fonds) · 6 se prend sur la
commande `boite`, qui porte la requête, construite en `--release`, sur le fonds de mesure,
sur l'établi, au
contrôle du § 7 ; elle n'est pas une porte de CI, où le temps varie d'une machine à l'autre.

---

## 3. Les invariants et leurs tests

Chaque invariant verrouille une décision. Un invariant sans test est une intention.

| # | Invariant | Test | Verrouille |
|---|---|---|---|
| I01 | Rien d'engendré n'est stocké | Parcourir les documents ; échouer sur tout champ de la liste interdite du [§ 30 · 13](30-modele-de-domaine.md#13-ce-que-le-modèle-interdit-de-stocker), et sur toute clé hors de celles du schéma, les clés de l'import comprises : celles d'`imports`, d'`origines_declarees`, des stems, de leurs MIDI et des noms d'origine. Un texte libre ne se lit pas : le chemin d'un nom d'origine, d'une déclaration ou d'un jeu, et le nom d'un générateur | [ADR-001](adr/adr-001-un-seul-materiau.md) |
| I02 | Transposer change tous les rendus et aucune donnée hors la tonique de référence | Pour chaque morceau d'un jeu de test : transposer de +n, réengendrer tous les rendus, vérifier qu'aucun n'a gardé l'ancienne valeur et que seule la tonique a changé dans le document | [ADR-008](adr/adr-008-hauteurs-relatives.md) |
| I03 | Modifier un bloc change ses occurrences, sauf là où un écart vise le même élément | Propriété sur blocs et écarts aléatoires ; et sur des paroles reprises : modifier une ligne de l'occurrence reprise change celles qui la reprennent, sauf là où elles ont leur propre ligne | [ADR-007](adr/adr-007-blocs-et-occurrences.md) |
| I04 | Aucune proposition ne devient décision sans geste | Importer 100 résultats d'analyse et demander 100 pistes : zéro élément décidé | [ADR-004](adr/adr-004-proposer-n-est-pas-decider.md) |
| I05 | Toute valeur non décidée porte sa marque dans tout rendu | Morceau entièrement proposé ; chaque rendu ; chaque valeur affichée, engendrées comprises, doit porter `~` ou `—` | [ADR-004](adr/adr-004-proposer-n-est-pas-decider.md) |
| I06 | Toute piste affichée est validée ; au moins deux, ou l'aveu | Banc de demandes avec un fournisseur simulé qui renvoie des candidats non conformes | [ADR-005](adr/adr-005-des-pistes-pas-des-reponses.md) |
| I07 | Le morceau vide se rend et se diagnostique sans erreur | Morceau à identité seule ; tous les rendus, tous les diagnostics | [ADR-006](adr/adr-006-le-partiel-est-normal.md) |
| I08 | Aucun cardinal en dur | Toute la suite sur des albums de 0, 1, 11 et 57 morceaux ; recherche statique des littéraux de cardinal dans la logique d'album | [ADR-006](adr/adr-006-le-partiel-est-normal.md) |
| I09 | Tout agrégat déclare son assiette | Pour chaque diagnostic et chaque requête agrégée, la sortie contient les trois nombres de l'assiette | [ADR-006](adr/adr-006-le-partiel-est-normal.md) |
| I10 | Trois répliques convergent | Opérations concurrentes aléatoires sur trois répliques, synchronisation dans un ordre aléatoire, états égaux | [ADR-002](adr/adr-002-local-first.md) |
| I11 | Aucune fusion ne produit une valeur que personne n'a écrite : ni un texte caractère par caractère, ni un accord ou une hauteur champ par champ | Deux répliques modifient hors ligne la même ligne, le même accord, la même hauteur : après synchronisation, deux variantes intactes de chacun, dont une « à trancher ». Un objet harmonique, une hauteur et une provenance s'écrivent d'un bloc, comme un objet neuf, jamais champ par champ ; les modifications concurrentes d'un même attribut sont relevées à la synchronisation et présentées « à trancher » | [ADR-003](adr/adr-003-crdt-et-miroir-durable.md) |
| I12 | Le miroir durable fait un aller-retour fidèle | Documents → miroir → documents ; teneurs égales ([§ 31 · 2.6](31-persistance-et-synchronisation.md#26-la-teneur)) | [ADR-003](adr/adr-003-crdt-et-miroir-durable.md) |
| I13 | Les dérivés sont jetables | Supprimer tous les dérivés, les reconstruire, comparer les empreintes canoniques. Pour l'index de recherche ([§ 31 · 7](31-persistance-et-synchronisation.md#7-les-dérivés)), ce sont celles des réponses entières d'un jeu de requêtes fixé, chacune le SHA-256 de son JSON : après chaque geste, une annulation et une écriture refusée, l'index tenu et un index neuf, bâti à l'appel, rendent les mêmes, et le fonds rouvert, qui le rebâtit, rend celles d'avant sa réouverture (le test 1 du [§ 31 · 10](31-persistance-et-synchronisation.md#10-les-tests-qui-verrouillent-ce-document)) | [ADR-003](adr/adr-003-crdt-et-miroir-durable.md) |
| I14 | Les captations sont immuables | Empreinte de chaque objet égale à son nom ; aucune écriture sur un objet existant ; éprouvé aussi sur la copie en flux d'un fichier versé ([§ 31 · 6.1](31-persistance-et-synchronisation.md#61-adressage-par-contenu)), coupée à chaque étape, entre deux tronçons compris, et sur une copie qui ne donne pas l'empreinte attendue ou dont la captation est déjà rangée | [ADR-003](adr/adr-003-crdt-et-miroir-durable.md) |
| I15 | Aucune captation n'est évincée avant accusé de réception | Nœud coupé, capter, purger le cache : la captation survit | [ADR-002](adr/adr-002-local-first.md) |
| I16 | Tout ce qui est local marche réseau coupé | Parcours S1 entier en mode avion ; avant INC-4, la part de S1 déjà livrée ([§ 40 · 9](40-architecture.md#9-trajectoire-de-construction)) | [ADR-002](adr/adr-002-local-first.md) |
| I17 | Aucune information portée par la seule couleur | Analyse statique des classes `sem-` ; différence de pixels ≥ 2 % couleur supprimée ([§ 50 · 6.5](50-interfaces-et-appareils.md#65-comment-on-le-vérifie)) | [ADR-010](adr/adr-010-trois-appareils-mode-encre.md) |
| I18 | Aucune animation ni horloge en mode encre | Contrôle statique des styles et des scripts du profil lutrin | [ADR-010](adr/adr-010-trois-appareils-mode-encre.md) |
| I19 | La même pagination au lutrin et à l'impression | Même nombre de pages, mêmes coupures ; aucune mesure coupée entre deux pages sur un morceau de 150 mesures | [ADR-010](adr/adr-010-trois-appareils-mode-encre.md) |
| I20 | Un rendu figé ne change jamais ; aucun code n'interprète les traits (ni reconnaissance, ni détection de symbole, ni décision) : l'affichage, l'extraction d'un PDF annoté et le rattachement d'un trait à une section par sa boîte englobante sont les seules lectures de leur géométrie | Annoter, modifier la forme, réengendrer : empreinte du rendu annoté inchangée ; contrôle statique : aucun appel ne lit la géométrie des traits hors de ces trois lectures | [ADR-011](adr/adr-011-encre-ancree-rendu-fige.md) |
| I21 | L'écoute de contrôle ne produit pas de son exportable ni d'effet | Contrôle statique du graphe audio : échantillonneur, lecteur de prise (ralenti à hauteur constante), volume, sortie ; aucune exportation audio | [ADR-009](adr/adr-009-ecoute-de-controle.md) |
| I22 | Hors la route d'appairage, aucune requête n'aboutit sans jeton, par aucun chemin ; aucun en-tête d'identité injecté n'est cru | Toutes les routes appelées sans jeton, par l'adresse locale, l'adresse du foyer et, s'il existe, le réseau privé ; puis avec des en-têtes d'identité forgés. Sur la route d'appairage : un code invalidé après cinq essais faux, un seul appairage ouvert à la fois, et un relais qui ne connaît pas le code n'obtient ni jeton ni clé épinglée | [ADR-021](adr/adr-021-cle-du-noeud-epinglee.md) |
| I23 | Aucun envoi distant sans consentement ; journal complet | Passerelle avec fournisseur distant simulé : sans consentement, zéro appel ; avec, une ligne de journal par appel | [ADR-015](adr/adr-015-passerelle-ia.md) |
| I24 | Pupitre fonctionne Internet coupé | Résolution publique et sorties coupées : le nœud démarre, les applications chargent les échantillons à partir d'INC-3 (servis par le nœud, jamais par un hôte public), synchronisent, appairent | [ADR-021](adr/adr-021-cle-du-noeud-epinglee.md) |
| I25 | Les rendus sont déterministes | Deux engendrements des mêmes données : mêmes empreintes | [ADR-011](adr/adr-011-encre-ancree-rendu-fige.md) |
| I26 | Transposer la table translate les noms, case à case, sans changer ni position ni chiffre | Par propriété, sur les 24 tonalités du cahier, couche sombre affichée : d'une tonalité à une autre du même mode, chaque case garde sa rangée, sa colonne et son chiffre romain, et son nom se translate de l'intervalle entre les deux toniques, orthographié selon l'arbitrage A17, à l'enharmonie près pour les cases qui porteraient une double altération, écrites à l'enharmonique simple ([Q21](90-questions-ouvertes.md#q21--comment-sécrivent-les-cases-de-la-table-)). Les critères 3 et 4 de [MIC-12](20-sfd/22-micro-motif-et-phrase.md#mic-12--parcourir-la-table-de-la-tonalité) en sont des cas | [ADR-008](adr/adr-008-hauteurs-relatives.md) |
| I27 | La palette et MIC-06 classent une note de la même façon | Par propriété, sur chaque accord de la table dans les 24 tonalités, et sur chaque note de la tonalité tenue sur lui sans mouvement conjoint : le rôle que lui donne [MIC-06](20-sfd/22-micro-motif-et-phrase.md#mic-06--lire-la-relation-mélodie-harmonie) (note de l'accord, tension, note étrangère) est celui de la [palette](20-sfd/22-micro-motif-et-phrase.md#mic-13--lire-la-palette-dun-accord) (appui, tension, frotte). Le critère 4 de MIC-13 en est le cas d'une mélodie | [ADR-001](adr/adr-001-un-seul-materiau.md) |
| I28 | Toute modification d'un document naît d'une opération nommée | Contrôle statique : hors de l'adaptateur `Documents`, qui applique les opérations nommées, aucun code n'écrit dans un document, ni l'interface, ni le module Kotlin. Chaque opération, jouée sur un document de test, y laisse une seule modification atomique par document qu'elle touche, avec son message ([§ 31 · 3](31-persistance-et-synchronisation.md#3-les-opérations-nommées)) ; l'historique d'un document de test ne porte aucune modification sans le message d'une opération connue, la genèse, la naissance de chaque document, les migrations et la réparation au démarrage comprises ([§ 31 · 2](31-persistance-et-synchronisation.md#2-les-documents)), chacune une opération nommée avec son message (« Fonds créé », « Référence réparée : … »). La synchronisation et la restauration ne font que reprendre des modifications nées ainsi ; un conflit qu'elles relèvent s'écrit par une opération nommée de plus, que conçoit la PR du lot 3 | [ADR-003](adr/adr-003-crdt-et-miroir-durable.md) |
| I29 | Aucune notification : Pupitre ne dit rien hors de l'application, et un état ou un échec s'y affiche en bandeau | Contrôle statique : ni greffon ni API de notification, dans l'interface comme côté natif. Une écriture refusée puis, à partir du lot 4 d'INC-1, une sauvegarde en échec, simulées, s'affichent en bandeau, et rien ne paraît hors de l'application. Seule y échappe la notice qu'Android demande pour un enregistrement au premier plan, au carnet : elle dit qu'un enregistrement est en cours, et rien d'autre | [A14](90-questions-ouvertes.md#les-arbitrages-pris-dans-cette-conception) |
| I30 | Aucun test n'écrit dans le dossier de l'application, et le mode démonstration n'atteint jamais le fonds de Sacha | Chaque adaptateur reçoit ses chemins de qui le lance ([§ 31 · 1](31-persistance-et-synchronisation.md#1-trois-natures-de-données-quatre-lieux)). Une étape du job `windows`, « La sentinelle d'I30 », relance les tests de l'application avec le dossier de l'application du système redirigé vers un dossier sentinelle, vide ; parmi eux, le garde-fou, ignoré ailleurs, vérifie que la redirection porte : le dossier que l'application résout pour elle-même, par Tauri, est dans la sentinelle, sinon il échoue. Sous Windows, `APPDATA` et `LOCALAPPDATA` seules n'y suffisent pas, puisque Tauri lit ce dossier par `SHGetKnownFolderPath` ; la redirection pose donc `USERPROFILE` sur la sentinelle, que Windows développe dans le chemin par défaut de ce dossier, et `APPDATA` et `LOCALAPPDATA` sur ses sous-dossiers `AppData\Roaming` et `AppData\Local`, créés vides avant le lancement : sans eux, `SHGetKnownFolderPath` échoue, et le garde-fou échouerait toujours au lieu de garder quelque chose. Les dossiers de l'application, locaux et itinérants, y tombent, comme tout ce qui lit `USERPROFILE`, `APPDATA` ou `LOCALAPPDATA` ; le dossier personnel (`FOLDERID_Profile`, `home_dir` de Tauri et de `dirs`) et le dossier temporaire (`TMP`) n'y tombent pas, et le contrôle statique seul les refuse. `appDirectoriesOverride` de Tauri ne suffit pas seul : il ne redirige que ce que Tauri résout, et un appel qui trouve le dossier par `dirs` ou par `SHGetKnownFolderPath` lui échappe, sans rien laisser dans la sentinelle. L'étape pose la redirection sur `cargo test` lui-même, avec `CARGO_HOME` et `RUSTUP_HOME` posés à leurs vrais dossiers, lus avant elle : sans eux, comme sur le poste, `cargo` et `rustup` tirent leurs dossiers de `USERPROFILE`, et chercheraient la chaîne dans la sentinelle. L'étape échoue ensuite si un fichier paraît dans la sentinelle. Un second test donne au seul endroit qui reçoit les chemins du système un dossier d'application jetable, où la racine des données d'un fonds témoin, `donnees/`, côtoie `demonstration/`. Il y ouvre le mode démonstration, et échoue si l'empreinte d'un fichier de `donnees/` change, si un fichier y paraît, ou si une idée du fonds témoin paraît dans la démonstration. Un contrôle statique refuse, dans les `src/` des crates de `crates/` et de l'établi, hors du seul endroit qui reçoit les chemins du système, le module `systeme` de l'établi, tout appel qui en devine un (dossier de l'application, dossier personnel, dossier temporaire), qui lit l'horloge, qui tire l'aléa ou qui lit la place libre du disque, et tout code non sûr (`unsafe`) : la place libre se lit dans `systeme` seul, par `GetDiskFreeSpaceExW`, déclaré dans le seul bloc `unsafe extern "system"` du dépôt ; il refuse aussi la naissance d'un acteur d'Automerge, sauf dans les documents sur fichiers, au démarrage du fonds et dans l'application des opérations nommées, son adaptateur en mémoire compris. Les tests de `tests/` sont hors de ce contrôle ; ceux de l'établi vivent dans son `src/`, où le seul `temp_dir` admis est celui de `dossier_jetable`. Chaque test prend son dossier jetable par une seule fonction de sa crate, dans le dossier temporaire du système, jamais dans le dossier de l'application | [M-0001](modele/decisions/M-0001-ecosysteme-des-applications-personnelles.md) |
| I31 | L'interface n'exécute que le code de Pupitre, et n'appelle que les commandes que ses droits nomment | Un test relit `tauri.conf.json` : la CSP existe, a une directive `default-src` et égale le bloc du [§ 40 · 7.5](40-architecture.md#75-linterface-la-csp-et-les-commandes), ce que vérifie `verif-faits.mjs` ; elle n'admet ni origine hors de l'application, ni `'unsafe-inline'`, ni `'unsafe-eval'` ; et ni `dangerousDisableAssetCspModification`, ni `assetProtocol`, ni `devCsp`, ni `useHttpsScheme` n'est posé. Un test relit les droits de chaque plateforme : chaque commande permise y est nommée, une à une, et aucun droit ne s'y écrit en objet, qui étendrait sa portée ; aucun droit ne nomme une commande que l'application n'a pas, aucun ne donne un greffon à l'interface, aucun ne vaut pour une origine distante ou une autre vue ; et aucun droit ne s'écrit hors de ces fichiers, ni en ligne dans `tauri.conf.json`, ni par `build.rs`, ni dans le code de l'établi (`add_capability`, un `generate_context!` qui reçoit des arguments). Le manifeste de l'application, dans `build.rs`, se tire de `commandes::NOMS`, sans droit par défaut ; `generate_handler!` paraît une fois et nomme les mêmes commandes ; le `Cargo.toml` de l'établi ne tire pas la fonction `protocol-asset` de Tauri. Un contrôle statique de l'interface refuse le HTML posé hors de la table et de la palette, qui reçoivent le SVG du noyau, un style en attribut et le stockage du navigateur ; il n'admet l'horloge (`Date::new_0`, `Date::now`, `performance`) que dans `date_du_jour`, et `Date::new_0` aussi dans `decalage_du_geste` ; les lectures à l'heure locale (l'année, le mois, le jour, le jour de la semaine, l'heure et les minutes, de `get_full_year` à `get_minutes`, un texte à la manière du pays, `to_locale`, `Intl` et `DateTimeFormat`, la date ou l'heure en texte, `to_date_string` et `to_time_string`, une date construite à l'heure locale, `new_with_year_month_day`, chacune aussi sous sa forme camelCase) que dans `date_du_jour` ; et le décalage local (`get_timezone_offset`) que dans `decalage_du_geste` et `decalage_a`. Chaque fonction admise se suit de son `fn` à l'accolade qui ferme son corps ; une lecture en UTC (`getUTCDate`) n'est pas une lecture locale. Le protocole des captations s'enregistre en asynchrone, et aucun protocole en synchrone, ce qu'un test relit dans `src/lib.rs` ; il ne sert que l'audio d'une prise ou d'un stem rangés, d'un format qui a un type, et rend 404 à toute autre requête : un chemin mal formé, ce qu'un test de l'établi vérifie, et, sur les deux paires d'adaptateurs, une empreinte inconnue, un MIDI, un texte versé, un manifeste, un rapport d'import, un fichier illisible ou une prise `caf` ; ses réponses suivent les règles du noyau, `nosniff` compris, et un refus du fil rend 500, sans corps ([§ 40 · 7.5](40-architecture.md#75-linterface-la-csp-et-les-commandes)). Un texte piégé (`<script>`, `<img onerror=…>`), saisi dans une idée, dans une étiquette ou dans le nom d'une requête enregistrée, s'affiche tel quel. À l'œil, chaque écran s'ouvre et sert dans l'application installée (§ 7) | [ADR-022](adr/adr-022-documents-cote-natif.md) |

---

## 4. Les critères d'acceptation de la SFD

Chaque fonction de la [SFD](20-sfd/README.md) porte des critères d'acceptation numérotés,
écrits pour être **exécutables** :

> *Étant donné* un état de départ, *quand* un geste ou un événement, *alors* un résultat
> observable.

Un critère qui ne peut pas l'être est marqué `[à l'œil]` et dit pourquoi. La partie
vérifiable d'un tel critère est automatisée ; seule la partie physique reste à l'œil, et
aucune ne se cache derrière l'autre.

### 4.1 Les critères livrés

Un critère est livré quand le code le tient en entier et qu'un test le prouve. Chaque critère
livré a au moins un test Rust qui le **nomme** et qui **en calcule l'exemple** : il rejoue le
cas même que le critère écrit, et une règle que son exemple dément y casse un test, au lieu de
passer en silence ([LE-6](registre.md)). Le nom du test suit la forme des tests d'INC-0 : le
code de la fonction en minuscules, son numéro collé, puis celui du critère ;
`mic12_1_do_majeur` nomme le critère 1 de
[MIC-12](20-sfd/22-micro-motif-et-phrase.md#mic-12--parcourir-la-table-de-la-tonalité). Le
test porte `#[test]`, ou un autre attribut de test, sans `#[ignore]`, même sous `cfg_attr` :
un test propre à un système se garde par `#[cfg(…)]`. La porte vérifie le nom et les
attributs ; la revue de la PR vérifie que le test calcule bien l'exemple, et qu'il tourne
dans un job de la CI.

La PR qui livre un critère en entier l'inscrit dans le tableau ci-dessous, une ligne par
fonction, par numéros et par plages (« 1, 4, 7 à 10 ») ; « Livrés par » dit l'incrément, et
le lot s'il y en a un. Un critère qui arrive par parts a un test nommé pour chaque part, et ne
s'inscrit qu'avec la dernière : REN-04 · 1 a déjà le sien, mais la grille qu'il suppose
n'arrive qu'en INC-2. La partie vérifiable d'un critère `[à l'œil]` a son test comme les
autres ; ce qui ne peut pas tourner en CI, un geste à l'œil ou une mesure sur l'appareil de
référence, se vérifie au [§ 7](#7-les-contrôles-à-lœil-sur-lappareil).

Les numéros des critères sont stables ([SFD, « Identifiants »](20-sfd/README.md#identifiants)) :
un nouveau critère prend le numéro qui suit le dernier, et un critère retiré garde le sien, son
texte barré. Une renumérotation, la porte ne la voit pas : la revue d'une PR qui touche des
critères compare leurs numéros à ceux de `main`.

Le job `documentation` le vérifie, par `verif-faits.mjs`. Il refuse des critères numérotés avec
un trou ou un doublon, ou une fonction de la SFD dont aucun critère ne se lit ; un critère
inscrit que la SFD n'a pas, qu'elle a retiré, ou qu'aucun test qui tourne ne nomme ; une
fonction Rust nommée d'après un critère que la SFD n'a pas ou qu'elle a retiré, ou nommée
`mic_12_1_…`. Il ne voit pas un critère livré que la PR n'inscrit pas : la revue le voit.

| Fonction | Critères | Livrés par |
|---|---|---|
| [CAP-01](20-sfd/21-capter-et-organiser.md#cap-01--capter-en-un-geste) | 6 | INC-1, lot 1 |
| [CAP-02](20-sfd/21-capter-et-organiser.md#cap-02--trier-la-boîte-didées) | 1, 3, 7, 8 | INC-1, lot 1 |
| [CAP-03](20-sfd/21-capter-et-organiser.md#cap-03--importer-un-fonds-existant) | 1 à 3, 7 à 13 | INC-1, lot 1 |
| [CAP-06](20-sfd/21-capter-et-organiser.md#cap-06--interroger-le-fonds) | 7 à 10 | INC-1, lot 1 |
| [CAP-07](20-sfd/21-capter-et-organiser.md#cap-07--voir-le-fonds) | 4 | INC-1, lot 1 |
| [MIC-12](20-sfd/22-micro-motif-et-phrase.md#mic-12--parcourir-la-table-de-la-tonalité) | 1 à 4, 9 | INC-0 |
| [MIC-13](20-sfd/22-micro-motif-et-phrase.md#mic-13--lire-la-palette-dun-accord) | 1 à 3, 5 | INC-0 |
| [REN-04](20-sfd/28-rendus-encre-impression.md#ren-04--diagrammes-de-manche) | 2 | INC-0 |
| [REN-08](20-sfd/28-rendus-encre-impression.md#ren-08--diagrammes-de-clavier) | 1 | INC-0 |

Les critères d'INC-0 y sont entrés avec la porte, le 2026-11-09, chacun relu contre son test.
D'autres tests d'INC-0 nomment un critère dont ils ne tiennent qu'une part
([pistes](pistes.md)).

Trois critères de [CAP-03](20-sfd/21-capter-et-organiser.md#cap-03--importer-un-fonds-existant)
restent hors du tableau au lot 1 d'INC-1 : le 4, le 5 et le 6. Le 5 attend les morceaux, et le
6, les analyses : ni les uns ni les autres n'existent au lot 1. Le 4 n'est livré qu'en part,
celle « sans morceaux » : aucun morceau n'existe au lot 1, et son test nommé (`cap03_4_…`)
prouve que des noms semblables ne créent ni lien ni regroupement ; il ne s'inscrit pas au lot 1.
Le 8 et le 12 sont entrés à la tranche 5 (PR #54), avec l'écran qui les livre : le 8, par la
proposition d'un jeu de stems à l'inspection (`jeu_propose`), puis par l'écran de l'import, qui
la dit en attente ; le 12, par la lecture simple, dont le test de l'interface montre les faits
et « Lecture impossible sur cet appareil. » d'une prise que l'appareil ne dit pas lire.

---

## 5. Le banc d'évaluation des analyseurs

**Aucun analyseur n'entre sans mesure, et aucune confiance n'est affichée sans
calibration.**

### 5.1 Le jeu de référence

Une vingtaine de prises **du fonds réel**, choisies pour couvrir les situations du
persona : voix seule, guitare et voix, piano et voix, mix dense, fragment court, prise
longue sans métronome. La maîtrise d'ouvrage les annote une fois, en s'aidant de Pupitre
lui-même (tapotage, saisie de grille), dès que le tapotage
([MOR-03](20-sfd/24-morceau.md#mor-03--découper-une-prise-à-loreille)) est livré dans
INC-4 :

| Annotation | Sur combien de prises |
|---|---|
| Pulsations et premiers temps | Toutes |
| Tonalité | Toutes |
| Accords par mesure | Une dizaine |
| Notes de la voix | Quelques phrases par prise, sur une dizaine de prises |
| Frontières de sections | Toutes |
| Texte chanté | Quelques passages |

Coût estimé : une journée (6 à 10 heures), étalée ; chronométrer les trois premières
prises. Sans ce jeu, les confiances affichées seraient des promesses
([Q10](90-questions-ouvertes.md)).

### 5.2 Les mesures

| Tâche | Mesure |
|---|---|
| Pulsations, premiers temps | F-mesure à ± 70 ms |
| Tonalité | Score pondéré : quinte, relative et parallèle comptent partiellement |
| Accords | Taux de recouvrement pondéré par la durée, vocabulaire majeur-mineur puis septièmes |
| Mélodie | F-mesure par note : attaque à ± 50 ms, hauteur à ± 50 cents |
| Frontières | F-mesure à ± 0,5 s et à ± 3 s |
| Texte | Taux d'erreur par mot |

### 5.3 Les seuils et leur effet

- Un analyseur **entre** s'il fait mieux que le précédent sur le jeu de référence, tâche
  par tâche.
- Sur une prise dont **plus de la moitié des mesures** sont douteuses (détecteurs en
  désaccord, ou confiance basse), la grille proposée ne s'affiche **pas** comme une
  grille, mais comme une **liste d'indices par mesure**, avec le taux de doute. Une grille
  à 60 % de doute présentée comme une grille serait une affirmation.

### 5.4 La calibration des confiances

Une confiance affichée de 0,8 doit vouloir dire « juste huit fois sur dix » sur le jeu de
référence. Le banc trace la courbe de fiabilité et corrige les confiances brutes de
chaque analyseur.

```mermaid
xychart-beta
  title "Courbe de fiabilité, exemple illustratif"
  x-axis "Confiance annoncée" ["0,1", "0,3", "0,5", "0,7", "0,9"]
  y-axis "Taux de justesse observé" 0 --> 1
  line [0.1, 0.3, 0.5, 0.7, 0.9]
  line [0.05, 0.15, 0.3, 0.55, 0.7]
```

*Diagonale : un analyseur parfaitement calibré. Courbe basse : un analyseur trop sûr de
lui, dont les confiances doivent être corrigées avant d'être affichées. Chiffres
illustratifs.*

---

## 6. Le banc des pistes génératives

Cinquante demandes types, tirées des cas de Sacha (variantes de ligne en anglais et en
français, contraintes syllabiques variées, doctrine active ou non), jouées contre chaque
fournisseur et chaque modèle candidat.

| Mesure | Seuil d'entrée |
|---|---|
| Demandes rendant au moins deux pistes valides | ≥ 80 % |
| Motifs de rejet par la validation | Relevés, pour améliorer les gabarits d'invite |
| Latence par demande | ≤ 20 s en local ; en distant, mesurée au banc avec un effort réglé explicitement |
| Coût par demande, en distant | Relevé et affiché |

---

## 7. Les contrôles à l'œil, sur l'appareil

Ce qu'aucun test automatique ne mesure, vérifié à chaque version qui touche l'affichage,
la capture ou le stockage, et consigné avec sa date.

| Contrôle | Appareil | Critère |
|---|---|---|
| Lisibilité d'une fiche de travail à bout de bras, sur un pupitre, à la lumière du jour | 📖 | Tout se lit sans se pencher |
| Images rémanentes après dix tours de page | 📖 | Aucune information parasite |
| Latence du stylet dans Pupitre, et par le chemin PDF | 📖 | L'écriture suit le geste (H02) |
| Du téléphone verrouillé à l'enregistrement | 📱 | ≤ 3 s, chronométré en mode avion et après une veille (H01) |
| « Garder » au compagnon, mains revenant du clavier | 📱 | Un geste, sans viser |
| Écoute de contrôle au casque et au haut-parleur | 📱 💻 | Accords et mélodie reconnaissables ; aucune latence gênante |
| Écoute d'un accord ou d'une suite au haut-parleur de la tablette | 📖 | Accords reconnaissables ; rien ne bouge à l'écran pendant l'écoute (A19) |
| Une page du cahier des tables, à bout de bras, couche sombre affichée | 📖 🖨 | La famille de chaque case se lit à la forme de son cadre, sans lire le nom de la rangée ; chaque flèche mène à une case de la rangée voisine |
| Impression d'une fiche en noir et blanc | 🖨 | Doigts, cordes à vide, cordes étouffées, barré et épinglage distinguables |
| Retrouver une idée désignée d'avance, par attribut ou par texte, dans le fonds de mesure ([§ 31 · 10](31-persistance-et-synchronisation.md#10-les-tests-qui-verrouillent-ce-document)), ouvert en mode démonstration ([§ 31 · 1](31-persistance-et-synchronisation.md#1-trois-natures-de-données-quatre-lieux)) | 💻 au lot 1 d'INC-1 ; 📱 au lot 2, sur le téléphone de référence | Au plus 10 s du premier geste à l'idée ouverte, chronométré ; les résultats paraissent en moins d'une seconde, mesuré automatiquement ([CAP-06](20-sfd/21-capter-et-organiser.md#cap-06--interroger-le-fonds) · 6, IR-3). Les 300 morceaux du critère s'y ajoutent avec INC-2 |
| Ouvrir l'application en mode démonstration, sur le fonds de mesure ([§ 31 · 1](31-persistance-et-synchronisation.md#1-trois-natures-de-données-quatre-lieux)), jusqu'à la boîte d'idées affichée | 💻 au lot 1 ; 📱 au lot 2 | Chronométré ; la première mesure fixe la cible, écrite ici |
| Installer une version par-dessus la précédente, sur un fonds qui a des idées et des captations | 💻 dès le lot 1, sur des essais, sous `app.pupitre.etabli` jusqu'à la `v0.3.0` ([§ 40 · 8](40-architecture.md#8-déploiement)) ; 📱 dès le lot 2 | Rien ne manque : les mêmes idées, le même journal du fonds, chaque captation relue contre son empreinte ([§ 40 · 8](40-architecture.md#8-déploiement)). « Le même journal » se vérifie par le nombre de ses entrées et son empreinte courte, que montre le volet du journal du fonds (« 3 entrées · empreinte 570cda »), relevés avant puis après l'installation ; l'empreinte est celle du journal entier (`empreinte_du_journal`) |
| L'interface dans l'application installée, CSP et droits posés ([§ 40 · 7.5](40-architecture.md#75-linterface-la-csp-et-les-commandes)) | 💻 au lot 1 ; 📱 au lot 2 | Chaque écran du lot s'ouvre et sert : ni fenêtre blanche, ni élément absent, ni geste sans effet ([AM-3](registre.md)) |
| Reconstruire un nœud neuf depuis la sauvegarde, par la procédure écrite | 🏠 | Rejouée une fois avant la mise en service, au lot 4 d'INC-1, et chronométrée : la durée et chaque écart à la procédure se consignent ici ([SYN-06](20-sfd/29-socle-donnees-appareils.md#syn-06--sauvegarder-et-restaurer) · 4). La PR de conception du lot 4 en fixe la cible |

**Les relevés.** Chaque passage se consigne ici : sa date, la version, le contrôle et ce
qu'on a vu.

| Date | Version | Contrôle | Résultat |
|---|---|---|---|
| 2026-11-02 | PR #3 | H09 : la fiche témoin, en SVG puis en PDF, sur la Note Air (📖) | Passe : mêmes pages, mêmes glyphes, rien ne déborde, les quatre cadres distincts. Le papier n'a pas pu se faire ([EM-1](registre.md)) |
| 2026-11-02 | `2111d3f` (PR #7) | L'établi installé (💻) : la tonalité d'un geste, la couche sombre, la cible en inverse, « Palette » et la fiche de l'accord, le focus au clavier, l'export du cahier, enregistré puis abandonné | Passe |
| 2026-11-02 | `2111d3f` (PR #7) | Les 24 tables, couche sombre affichée, à bout de bras (📖) ; un verso du cahier | Passe. Ces tables ont été rendues à part, depuis le même code : depuis la PR de la revue finale, la commande en ligne du cahier les rend (`cahier --couche affichee`) |
| 2026-11-02 | — | L'impression en noir et blanc d'une page du cahier et des diagrammes (🖨) | Reportée, faute d'imprimante disponible ([A23](90-questions-ouvertes.md#les-arbitrages-pris-dans-cette-conception)) |
| 2026-11-17 | `4d5998d` (PR #45) | L'interface dans l'application installée, CSP et droits posés (💻), sous `app.pupitre.etabli`, sur un fonds d'essai neuf, aux seuls textes que donnent les consignes de l'essai | Un écart. Vus : la table, « Palette » et la fiche de l'accord, sans fenêtre blanche ; l'export du cahier ; trois idées notées d'un geste, sans demande de titre ; le compte, chaque ordre et chaque contenu (« photo » dit « 0 idée · 3 interrogées ») ; une étiquette posée puis ôtée, deux idées reliées puis déliées, une idée retirée puis rétablie ; « Annuler » au bouton, puis par `Ctrl+Z` hors d'un champ, puis « Rien à annuler » ; les deux textes piégés d'I31, affichés tels quels ; chaque contrôle atteint au clavier, le focus visible ; Entrée tenue dans « Étiquette » vide, un seul refus au bandeau ; un second lancement, qui ne montre que le bandeau « Un autre processus tient la racine des données. ». L'écart : trente idées notées, la liste ne montrait que ses premières lignes, la page défilant à sa place. Les consignes faisaient naître le fonds au premier lancement : il naît à la première idée notée |
| 2026-11-17 | `6eb6610` (PR #45) | De même, la reprise des points que touche la correction | Deux écarts. Vus : toutes les idées au défilement, seule la liste défilant ; la liste qui remplit sa place à chaque taille de la fenêtre de l'application ; la molette qui remonte librement après une case cochée, un volet fermé ou un clic sur une légende ; un double clic sur « Rétablir », sans refus ; à 200 %, le volet sous la liste, chacun défilant en lui-même, aucun texte coupé hors du texte d'une ligne. Les écarts : la fenêtre de l'application, demandée à 1440 × 900, passait sous la barre des tâches ; Tab entrait au milieu d'une liste défilée, qui sautait |
| 2026-11-17 | `5c9380b` (PR #45) | De même, la seconde reprise | Passe. Vus : l'établi qui s'ouvre agrandi ; Tab qui entre dans la liste défilée sur sa première ligne entièrement vue, sans la faire bouger, puis avance de ligne en ligne jusqu'à sa fin ; Maj+Tab qui remonte de ligne en ligne, et qui, depuis « Fermer » du volet, va à la dernière ligne entièrement vue ; le focus rendu à la ligne qui avait ouvert le volet, la liste défilant jusqu'à elle ; `Ctrl+Z` sur une liaison, le focus resté sur sa ligne. Les points vus sur les deux têtes d'avant n'y ont pas été repris. Les tableaux des trois fiches sont restés vides : chaque point se relève sur la parole de la maîtrise d'ouvrage, qui les a dits bons. Le fonds d'essai se jette si la genèse du fonds change avant l'essai suivant |
| 2026-11-21 | `793d498` (PR #48) | La recherche et la vue du fonds dans l'application installée (💻), par-dessus l'établi de la tranche 3, sur son fonds d'essai, sur un écran de 1366 × 768 à 100 %. La maîtrise d'ouvrage a installé l'établi ; à sa demande, Claude a déroulé l'essai depuis PowerShell : les touches envoyées comme au clavier, le focus, les valeurs et le défilement lus dans l'arbre d'accessibilité de Windows, des captures de la seule fenêtre de l'établi | Un écart. Vus : l'établi qui s'ouvre sur le fonds, « Sans nœud · aucune archive » sur le fonds comme sur la table ; `/` hors d'un champ, qui porte le focus dans la recherche sans s'y écrire, et qui s'écrit dans un champ ; « eglise », qui trouve « Église du port » ; chaque critère seul, puis deux ensemble, et une période d'un jour, les parts « sans … » de l'assiette justes ; une requête enregistrée, lancée, renommée puis supprimée, le focus allant alors au champ « Nom », un nom et une étiquette piégés affichés tels quels ; Échap qui ferme le volet de l'idée, celui des retirées et celui du journal, le focus rendu à ce qui l'avait ouvert, et qui, dans la recherche, la vide sans fermer de volet ; la genèse du journal en « — », « 53 entrées · empreinte 94183f », les mêmes après une réouverture ; dans un second dossier de données, la page du fonds vide (« La boîte d'idées est vide. », « Aucune requête enregistrée. »), puis, la dernière idée retirée au clavier, le focus au champ « Noter une idée » ; à 1366 × 690 et à l'équivalent de 200 %, l'en-tête de l'établi resté en place, la boîte qui défile sous lui, le volet sous la liste, sans barre de défilement horizontale, et Tab qui avance sans faire sauter la liste ; le champ de date qui garde l'année à quatre chiffres (12345 tapé donne 2345). L'écart : dans le volet du journal, un message long, coupé sur une ligne, perdait son verbe (« supprimée », « renommée »), en plein écran comme à l'équivalent de 200 %. Les limites de l'essai : le lecteur d'écran n'a pas été écouté, et que le compte s'annonce sans s'empiler se lit dans le code (`aria-live="polite"`), non à l'oreille ; 200 % s'est imité par une fenêtre deux fois plus petite à 100 %, qui donne à la page la même place, sans toucher à l'échelle de Windows. Vu aussi, hors de la PR : à l'équivalent de 200 %, les titres « Provenance » et « Relier » de la liste se chevauchent, un défaut de la tranche 3, porté aux pistes |
| 2026-11-21 | `0d6b265` (PR #48) | De même, la reprise des points que touche la correction : l'établi installé par Claude par-dessus la tête d'avant, sur le même fonds d'essai, avec les mêmes limites | Passe. Vus : en plein écran comme à l'équivalent de 200 %, chaque ligne du journal du fonds sur trois lignes de texte au plus, le message entier quand il y tient (« … renommée « Le port, les bateaux et la criée du matin » ») ; au-delà, coupé par une ellipse au bout de la troisième ligne : en plein écran, le nom de requête de 155 caractères écrit pour l'essai y perd encore « supprimée », comme la décision de la maîtrise d'ouvrage du 2026-11-21 l'admet, et il paraît entier à l'équivalent de 200 %, où le volet, sous la liste, est plus large ; aucun blanc au défilement du journal, à la molette, par Page précédente, Page suivante, Début et Fin ; à l'équivalent de 200 %, Tab qui entre dans la liste du journal la fait paraître dans la boîte ; Échap qui ferme le journal et rend le focus à « Journal du fonds » ; les lignes de la boîte, restées sur une ligne. Trois gestes de plus portent le journal à « 56 entrées · empreinte a5dea4 ». Les autres points vus sur la tête d'avant n'y ont pas été repris |

---

## 8. Les portes de CI

**À la naissance du dépôt public** (2026-11-01, avant la première ligne de code) : trois
jobs, quatre portes
([CONVENTIONS](../CONVENTIONS.md#portes-de-ci)). Le job `socle`, fourni par le modèle, porte
`socle / secrets`, qui refuse un secret dans un commit, et `socle / confidentialite`, qui
refuse une donnée d'identité dans le diff, les messages de commit ou le texte de la PR. Le
job `contenu` refuse les données personnelles détectables mécaniquement dans les fichiers du
dépôt. Le job `documentation` vérifie que chaque diagramme se rend et que chaque lien interne
mène quelque part.

**INC-0** (2026-11-02) : les premières portes du code
([CONVENTIONS](../CONVENTIONS.md#portes-de-ci)). Le job `verifier` lance `cargo fmt`, `cargo clippy`
et les tests du noyau, du cahier et de l'interface. Le job `windows` construit l'établi, le passe
à `cargo clippy`, lance ses tests, et dépose l'installateur et le cahier des tables en artefacts.
Le job `mutants` éprouve les tests du noyau sur le diff de chaque PR, et `mutants-complet` rejoue
le passage entier chaque lundi.

**Après INC-0** (2026-11-04) : le job `documentation` vérifie aussi les faits recopiés, chacun
comparé à sa source ([CONVENTIONS](../CONVENTIONS.md#portes-de-ci)). C'est la porte due au motif
« Un compte recopié en plusieurs endroits », relevé trois fois (AM-1, LE-8, [LE-9](registre.md)).

**Après H07** (2026-11-05) : I14 a son test, dans `stockage` (`tests/captations.rs`,
`tests/h07.rs`) ; le job `verifier` refuse aussi un `Cargo.lock` en retard sur les `Cargo.toml`.

**Avant le lot 1 d'INC-1** (2026-11-09) : le job `documentation` refuse aussi un critère
inscrit au [§ 4.1](#41-les-critères-livrés) qu'aucun test ne nomme. C'est la porte due au motif « Une
spec qui se contredit », relevé trois fois (AM-2, LE-6, [LE-11](registre.md)).

**À la tranche 5 du lot 1 d'INC-1** (2026-11-22, PR #51) : le job `contenu` refuse aussi les
fichiers audio, MIDI et ChordPro des extensions que l'import reconnaît
([CONVENTIONS](../CONVENTIONS.md#portes-de-ci)) ; l'étape « Le fonds de mesure (test 13) » de
`verifier` éprouve le test 13 du
[§ 31 · 10](31-persistance-et-synchronisation.md#10-les-tests-qui-verrouillent-ce-document)
entier, le poids du fonds et la durée d'une compaction ; le job `windows` lance les tests de la
source à verser sur fichiers et de la place libre.

**À la tranche 5 du lot 1 d'INC-1, la PR (d)** (2026-11-28, PR #54) : le job `mutants` éprouve
aussi le protocole des captations (`crates/noyau/src/donnees/protocole.rs` : le type d'un
format, la plage et la réponse), et ses tests au noyau (`crates/noyau/tests/protocole.rs`)
rejoignent ceux que rejoue chaque mutant ; le job `windows` lance les tests du protocole dans
l'établi, de son enregistrement en asynchrone à la lecture d'une plage, qui ne garde aucun
fichier ouvert, et ceux de la captation à servir, sur fichiers.

La cinquième famille de garde-fous ([M-0001](modele/decisions/M-0001-ecosysteme-des-applications-personnelles.md)),
le test d'isolation des chemins de données, n'est pas due en INC-0, qui n'a aucun chemin de
données : ni stockage, ni `instance/`, `config/` ou `contenu/`. Ce test naît avec le stockage,
au lot 1 d'INC-1 : c'est l'invariant I30 ([§ 3](#3-les-invariants-et-leurs-tests)), dans la
ligne 4 du tableau ci-dessous. Il tourne dans le job `windows`, sans job de plus.
Le mode démonstration qu'il éprouve ouvre le jeu factice, dont les captations s'engendrent à
l'exécution ([§ 31 · 1](31-persistance-et-synchronisation.md#1-trois-natures-de-données-quatre-lieux)) :
aucune n'est suivie dans le dépôt.

**Depuis INC-0**, les portes du code s'ajoutent **une à une**, chacune justifiée par ce
qu'elle protège :

| Ordre | Porte | Protège |
|---|---|---|
| 1 | Le job `verifier` : `cargo fmt --check`, `cargo clippy -D warnings` et `cargo test` | Les erreurs grossières, à moindre coût ; puis la musique, par les tests unitaires et par propriétés du noyau |
| 2 | `cargo-mutants` sur le noyau | Des tests qui vérifient vraiment ([M-0001](modele/decisions/M-0001-ecosysteme-des-applications-personnelles.md)) |
| 3 | Les constructions Windows et Android (H10) | Des applications qui se construisent hors du poste, à l'identique |
| 4 | Invariants I01 à I31 | Les décisions |
| 5 | Bout en bout, trois profils, sur la construction navigateur | Les parcours |
| 6 | Restauration, chaque nuit en CI sur un jeu de test ; le nœud la rejoue chaque semaine sur les vraies données ([SYN-06](20-sfd/29-socle-donnees-appareils.md#syn-06--sauvegarder-et-restaurer)) | La durabilité |

**Où en est le tableau.** Les lignes 1 et 2 sont posées : `verifier`, `mutants` et
`mutants-complet`. La ligne 3 l'est pour Windows (`windows`) ; la construction Android reste à
poser avec l'application mobile. Dans la ligne 4, I17, I18, I19, I25, I26 et I27 ont leur test
depuis INC-0 ; I01, I10 et I28, depuis la tranche 2 du lot 1 d'INC-1, I01 étendu aux clés de
l'import en tranche 5 (PR #51) ; I09 et I13 ont leurs
tests depuis la tranche 4 (PR #47), pour les requêtes sur les idées et pour l'index de
recherche, les autres agrégats et les autres dérivés venant avec leur code ; I14 en a une
part depuis H07, reprise et étendue en tranche 1, puis en tranche 5 à la copie en flux d'un
fichier versé (PR #51), le reste venant en tranche 6 ; I30 a son garde-fou et son contrôle
statique depuis la tranche 3 (PR #43), le contrôle étendu en tranche 5 à la place libre du
disque et au code non sûr (PR #51), et son second test, la démonstration, vient en tranche 7 ; I31 a
ses tests de la CSP, des droits et du manifeste de l'application, et le contrôle statique de
l'interface, depuis la tranche 3 (PR #44), et ceux du protocole des captations depuis la
tranche 5 (PR #54) : son enregistrement en asynchrone, ses réponses, au noyau et dans l'établi,
et une empreinte connue ou inconnue, sur les deux paires d'adaptateurs ; I29 a
ses tests depuis la tranche 3 (PR #45), le contrôle statique, dans l'interface et côté natif,
et l'écriture refusée, qui revient en refus par le fil du fonds sans nommer de chemin de la
machine, et s'affiche en bandeau ; la sauvegarde en échec vient au lot 4 d'INC-1. Les autres
invariants attendent le code qu'ils verrouillent. Les écrans de la tranche 4 (PR #48), l'en-tête
de l'établi, les critères, la page d'un fonds vide, les requêtes enregistrées et le journal du
fonds, passent les contrôles statiques d'I17, d'I18 et d'I31 ; leurs règles ont leurs tests en
fonctions pures, dans `verifier`, et leurs branchements au document, qu'aucun test de composant
n'éprouve, se voient au contrôle « L'interface dans l'application installée » (§ 7), en
attendant la ligne 5. Les lignes 5 et 6 restent à venir.

**Une porte se corrige par le code ou le document qu'elle refuse, pas en l'affaiblissant**
à son premier faux positif. On n'assouplit une règle que si le faux positif est structurel,
et on l'écrit dans la PR.
