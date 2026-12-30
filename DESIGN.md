---
name: SOCGNA KOUYEM Childéric
description: Le site d'un ingénieur logiciel et architecte, dessiné comme une planche d'architecte sur papier à dessin.
colors:
  paper: "#F7F7F4"
  paper-deep: "#EBEAE5"
  tracing: "#EDECE7"
  sheet: "#FFFFFF"
  ink: "#111110"
  graphite: "#55534E"
  rule: "#D8D6D0"
  module-side: "#CFCCC5"
  vermilion: "#D7261E"
  on-vermilion: "#FFFFFF"
  vermilion-ink: "#B81F17"
  go: "#1F7A4D"
  schema: "#111110"
  schema-line: "#EFEBE3"
  schema-graphite: "#A29D93"
  vermilion-on-schema: "#FF8F7D"
  go-on-ink: "#4FC38A"
  night-paper: "#0D0D0C"
  night-deep: "#181816"
  night-tracing: "#151513"
  night-sheet: "#1C1B19"
  chalk: "#EFEBE3"
  night-graphite: "#A29D93"
  night-rule: "#2C2A26"
  night-schema: "#151412"
  vermilion-night: "#F0402F"
  on-vermilion-night: "#0E0D0B"
  vermilion-night-ink: "#FF6A52"
  go-night: "#4FC38A"
  note-orange: "#FFB866"
  note-blue: "#9BD4F5"
  note-yellow: "#FFE27A"
typography:
  display:
    fontFamily: "Familjen Grotesk, sans-serif"
    fontSize: "clamp(2.8rem, 5.6vw, 5.2rem)"
    fontWeight: 700
    lineHeight: 1.02
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "Familjen Grotesk, sans-serif"
    fontSize: "clamp(2rem, 3.4vw, 3.1rem)"
    fontWeight: 700
    lineHeight: 1.06
    letterSpacing: "-0.02em"
  section:
    fontFamily: "Familjen Grotesk, sans-serif"
    fontSize: "clamp(2rem, 3.6vw, 3.2rem)"
    fontWeight: 700
    lineHeight: 1.05
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Familjen Grotesk, sans-serif"
    fontSize: "1.28rem"
    fontWeight: 700
    lineHeight: 1.22
    letterSpacing: "-0.02em"
  quote:
    fontFamily: "Familjen Grotesk, sans-serif"
    fontSize: "1.22rem"
    fontWeight: 600
    lineHeight: 1.45
    letterSpacing: "-0.01em"
  notebook:
    fontFamily: "Familjen Grotesk, sans-serif"
    fontSize: "clamp(1.35rem, 2.2vw, 1.85rem)"
    fontWeight: 500
    lineHeight: 1.32
  ui:
    fontFamily: "Familjen Grotesk, sans-serif"
    fontSize: "16px"
    fontWeight: 700
    lineHeight: 1
  body:
    fontFamily: "Albert Sans, sans-serif"
    fontSize: "17px"
    fontWeight: 500
    lineHeight: 1.6
  lead:
    fontFamily: "Albert Sans, sans-serif"
    fontSize: "1.08rem"
    fontWeight: 500
    lineHeight: 1.6
  label:
    fontFamily: "Martian Mono, ui-monospace, monospace"
    fontSize: "11.5px"
    fontWeight: 500
    lineHeight: 1
    letterSpacing: "0.02em"
  annotation:
    fontFamily: "Martian Mono, ui-monospace, monospace"
    fontSize: "11px"
    fontWeight: 500
    lineHeight: 1
  code:
    fontFamily: "Martian Mono, ui-monospace, monospace"
    fontSize: "12.5px"
    fontWeight: 400
    lineHeight: 1.75
  signature:
    fontFamily: "Mrs Saint Delafield, cursive"
    fontSize: "74px"
    fontWeight: 400
    lineHeight: 1
rounded:
  hairline: "4px"
  sm: "6px"
  md: "10px"
  menu: "14px"
  lg: "16px"
  card: "20px"
  panel: "24px"
  sheet: "30px"
  pill: "999px"
spacing:
  xs: "8px"
  sm: "12px"
  md: "16px"
  gap: "20px"
  lg: "24px"
  xl: "32px"
  2xl: "48px"
  3xl: "72px"
  gutter: "clamp(20px, 5vw, 56px)"
  section: "clamp(80px, 10vw, 128px)"
components:
  button-primary:
    backgroundColor: "{colors.vermilion}"
    textColor: "{colors.on-vermilion}"
    typography: "{typography.ui}"
    rounded: "{rounded.pill}"
    padding: "16px 24px"
  button-small:
    backgroundColor: "{colors.vermilion}"
    textColor: "{colors.on-vermilion}"
    rounded: "{rounded.pill}"
    padding: "11px 18px"
  link-pencil:
    textColor: "{colors.ink}"
    typography: "{typography.ui}"
    padding: "0 0 5px"
  icon-button:
    backgroundColor: "{colors.paper-deep}"
    textColor: "{colors.ink}"
    rounded: "{rounded.pill}"
    size: "40px"
  lang-button:
    textColor: "{colors.ink}"
    rounded: "{rounded.pill}"
    height: "38px"
    padding: "0 11px 0 14px"
  lang-menu:
    backgroundColor: "{colors.sheet}"
    rounded: "{rounded.menu}"
    padding: "8px"
    width: "224px"
  cartouche-foot:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    height: "100px"
    padding: "0 48px"
  nav-docked:
    textColor: "{colors.ink}"
    height: "60px"
  chip:
    backgroundColor: "{colors.paper-deep}"
    textColor: "{colors.ink}"
    rounded: "{rounded.pill}"
    padding: "6px 12px"
  card-project:
    backgroundColor: "{colors.sheet}"
    rounded: "{rounded.card}"
    padding: "18px 20px 20px"
  card-quote:
    backgroundColor: "{colors.sheet}"
    typography: "{typography.quote}"
    rounded: "22px"
    padding: "32px"
  chapter-card:
    rounded: "{rounded.panel}"
    padding: "32px"
    width: "480px"
  contact-card:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.paper}"
    rounded: "{rounded.sheet}"
    padding: "clamp(36px, 6vw, 76px)"
  gherkin:
    backgroundColor: "{colors.schema}"
    textColor: "{colors.schema-line}"
    typography: "{typography.code}"
    rounded: "{rounded.lg}"
    padding: "18px 20px"
---

# Design System: SOCGNA KOUYEM Childéric

## Overview

**Creative North Star : « L'architecture sur papier »**

Le site est une planche d'architecte logiciel posée sur une table à dessin. Le fond est un papier à dessin presque blanc ; des bandes de papier calque portent une grille millimétrée discrète ; le crayon, la règle, l'équerre, le compas et la loupe interviennent là où un architecte les prendrait. Les titres de section sont des annotations de planche numérotées, les mesures sont des lignes de cote, la barre de navigation est un cartouche, et l'impression du CV porte un cartouche de pied comme une vraie feuille A4. Architecte veut dire ici architecte logiciel : aucune métaphore de bâtiment ou de ville.

Le fil rouge est la bille vermillon : la requête. Sur l'accueil, elle roule dans un circuit-jouet, un module par couche (interface, API, domaine, données, retour), puis sort du circuit par un rail pointillé jusqu'aux articles. La même bille est l'articulation du logo, le point actif des annotations, le repère de la règle graduée sous la barre, la sélection de la langue courante et la bille tombée du rail sur la page 404. Une seule couleur vive, un seul objet qui la porte.

Le ton est celui d'un dessin soigné et vivant, pas d'une démonstration technique : l'encre est presque noire, le papier presque blanc, le vermillon rare. Les gestes de la main (crayon qui écrit, gomme qui efface, signature tracée, trait de crayon sous les liens) donnent la chaleur ; la rigueur vient de la grille, du mono et des cotes. Le site est fait avec soin, en Rust, et peut le dire avec une phrase d'atelier.

**Key Characteristics:**
- Papier à dessin clair et nuit noire ; encre, graphite, vermillon. Jamais de crème chaude ni de bleu de plan.
- Trois voix typographiques et demie : Familjen Grotesk pour dire, Albert Sans pour expliquer, Martian Mono pour annoter, Mrs Saint Delafield pour signer, une seule fois.
- Outils de dessin réels comme ornements utiles : lignes de cote, équerre, compas, loupe, règle graduée, coordonnées CAO, calque de construction.
- Mouvement lent et amorti, déclenché par le défilement ou la main ; tout s'arrête quand le visiteur préfère moins de mouvement.
- Typographie française exacte, espaces insécables comprises.

## Colors

Une encre presque noire sur un papier presque blanc, un vermillon unique pour la requête, un vert discret réservé à la disponibilité ; la nuit inverse le papier en noir sans le teinter.

### Primary
- **Vermillon requête** (#D7261E ; nuit #F0402F) : la bille, les boutons d'action, le point actif des annotations, les lignes de cote, le trait de crayon des liens, le repère de la règle, le pouce de la barre de défilement tenu. Texte posé dessus : blanc #FFFFFF le jour, #0E0D0B la nuit.
- **Vermillon d'encre** (#B81F17 ; nuit #FF6A52) : le vermillon quand il devient texte (annotations, chiffres de cote, guillemets des citations, flèches de méthode, métrique d'un projet) et l'anneau de focus. Plus sombre pour tenir le contraste sur papier.
- **Vermillon sur schéma** (#FF8F7D) : annotation et guillemets quand le fond passe en mode schéma sombre.

### Secondary
- **Vert de service** (#1F7A4D ; nuit et sur encre #4FC38A) : uniquement la pastille de disponibilité, la coche d'API validée et le test au vert. Jamais décoratif.

### Neutral
- **Papier à dessin** (#F7F7F4 ; nuit #0D0D0C) : fond de page.
- **Papier calque** (#EDECE7 ; nuit #151513) : bandes alternées, toujours avec la grille (mineure 24px, majeure 120px).
- **Papier appuyé** (#EBEAE5 ; nuit #181816) : puces, boutons icônes, survols de menu, fonds de couverture.
- **Feuille** (#FFFFFF ; nuit #1C1B19) : cartes, menu de langue, modules du circuit, feuille A4 du CV.
- **Encre** (#111110 ; nuit #EFEBE3) : texte, traits des dessins, filet supérieur du cartouche, fond de la carte de contact (inversée la nuit).
- **Graphite** (#55534E ; nuit #A29D93) : texte secondaire, légendes, libellés des dessins.
- **Filet** (#D8D6D0 ; nuit #2C2A26) : bordures, séparateurs de cellules, rail à vide, graduations mineures.
- **Flanc de module** (#CFCCC5 ; nuit #0A0908) : l'épaisseur décalée sous les modules du circuit, rien d'autre.
- **Schéma** (#111110 ; nuit #151412, traits #EFEBE3, graphite #A29D93) : le mode schéma du chapitre domaine et les blocs Gherkin.

### Illustration
- **Post-it d'event storming** (orange #FFB866, bleu #9BD4F5, jaune #FFE27A, avec vermillon et blanc) : seulement dans les notes d'event storming du prologue et les croquis de couverture. Texte toujours #111110.

### Named Rules
**Règle de la bille unique.** Le vermillon appartient à la requête : s'il apparaît, il marque ce qui est actif, mesuré ou cliquable. Une surface qui porte deux aplats vermillon concurrents est fausse.

**Règle de la grille sur calque.** La grille ne vit que sur le papier calque (#EDECE7) et sur la carte de partage ; le papier de fond reste nu. Les bandes alternent entre blocs, jamais deux bandes calque à la suite.

**Règle de la nuit noire.** Le thème sombre est un noir neutre (#0D0D0C) avec un vermillon plus clair (#F0402F) ; ni bleu de plan, ni lueur, ni néon.

## Typography

**Display Font :** Familjen Grotesk (repli sans-serif), graisse 700 au plus, pour les titres, boutons, liens d'action, citations et chiffres. Une grotesque dessinée, un peu technique, qui reste chaleureuse.
**Body Font :** Albert Sans (repli sans-serif), graisse 500 par défaut, 600 et 700 pour l'accent. Une sans claire pour expliquer.
**Label-Mono Font :** Martian Mono (repli ui-monospace) pour tout ce qui annote : annotations numérotées, libellés des dessins, chiffres de cote, dates du journal, coordonnées CAO, Gherkin, cartouches.
**Signature :** Mrs Saint Delafield, uniquement pour la signature « Childéric » tracée au crayon.

Les quatre familles sont auto-hébergées dans `apps/web/public/fonts/` (woff2, sous-ensembles latin et latin-ext, `font-display: swap`).

### Hierarchy
- **Display** (700, clamp(2.8rem, 5.6vw, 5.2rem), interligne 1.02, -0.02em) : le titre du héros, qui s'écrit au crayon. Page 404 : clamp(2.4rem, 4.6vw, 4.2rem).
- **Headline** (700, clamp(2rem, 3.4vw, 3.1rem), 1.06) : titres de chapitre du voyage. Titres de section de l'acte II un cran plus grands (clamp(2rem, 3.6vw, 3.2rem), 1.05, 18ch au plus) ; titre de contact clamp(2.1rem, 4vw, 3.6rem).
- **Title** (700, 1.28rem, 1.22) : titres d'articles ; cartes projet 1.15rem.
- **Quote** (600, 1.22rem, 1.45, -0.01em) : témoignages ; épigraphes 600 1rem/1.5 ; citation du carnet de lecture 500 clamp(1.35rem, 2.2vw, 1.85rem)/1.32.
- **Body** (500, 17px, 1.6 ; 16px sous 560px) : texte courant. Texte de chapitre 1.08rem en graphite, 46ch au plus ; chapeau du héros clamp(1.08rem, 1.4vw, 1.25rem).
- **Label** (Martian Mono 500, 11.5px, capitales, +0.02em, chiffres tabulaires) : annotations numérotées. Libellés de dessin 11px ; méta de cartouche et coordonnées 10.5px, +0.03em.
- **Code** (Martian Mono 400, 12.5px, 1.75) : blocs Gherkin.

**Règle des trois voix.** La grotesque dit, la sans explique, le mono annote. Un libellé mono ne porte jamais une phrase ; un titre n'est jamais en mono.

**Règle de la typographie française.** Espace insécable (U+00A0) avant les deux-points ; espace fine insécable (U+202F) avant ; ? ! et %, et à l'intérieur des guillemets « ». Le Gherkin garde sa vraie syntaxe (« Fonctionnalité: »). Les citations en langue étrangère sont traduites, avec leur source exacte et la mention « (traduit de l'anglais) ».

## Layout

- **Conteneur** : `min(1240px, 100% - 2 × clamp(20px, 5vw, 56px))`, centré. Une seule valeur, `--container` (`style/base.css`), et un seul utilitaire, `layout-container`, partagés par la barre, chaque page et le pied de page : la changer là change tout le site. Une page ne la rétrécit jamais par un `max-width` : son contenu commence et finit aux bords de la barre.
- **Texte long** : pour rester lisible sans rétrécir la page, il se pose sur les colonnes de marge (`--margin-columns`, un tiers et deux tiers, une seule colonne sur téléphone) : à gauche ce dont il parle (titre de la clause, dates et thèmes de l'article, livre), à droite le texte. Seule l'installation, planche plein écran, y échappe.
- **Rythme** : sections de l'acte II à clamp(80px, 10vw, 128px) de marge verticale, contact à clamp(64px, 8vw, 104px) ; écarts de grille 20px ; piles de texte de chapitre à 18px ; cartes à 24 ou 32px de marge intérieure.
- **Voyage (accueil, acte I)** : une scène collante pleine hauteur porte le circuit ; les chapitres défilent par-dessus (texte 500px, carte 480px, large 720px) en alternant gauche, droite et pleine largeur. Le dessin se déplace et change d'échelle par étape.
- **Acte II** : grilles à trois colonnes (articles, publications), deux colonnes (témoignages), carte de contact 6/6, pied de page 2/1/1/1.
- **Points de rupture** : 1080px (liens resserrés, nom masqué dans la barre), 920px (passage mobile : menu plein écran, scène collante à 46vh sous la barre, chapitres empilés en bandes alternées, grilles à une colonne), 720px (CV à une colonne), 560px (corps 16px).
- **Feuille A4** : 210 × 297mm, marges 16mm, cadre intérieur à 8mm, impression sans marge de page.

## Elevation & Depth

Le site est plat comme une feuille : la profondeur vient des filets, des tons de papier et d'ombres portées douces, rares et teintées par l'encre.

**Shadow Vocabulary**
- **Bouton levé** (`0 8px 18px -8px var(--shadow-color)`, survol `0 12px 22px -8px`) : bouton principal hors barre et hors carte de contact.
- **Carte soulevée** (`0 18px 30px -18px var(--shadow-color)`) : survol des cartes projet, avec translation de -4px.
- **Menu posé** (`0 1px 2px rgba(17,17,16,.06), 0 12px 32px -12px var(--shadow-color)`) : menu de langue.
- **Feuille sur table** (`0 30px 60px -30px var(--shadow-color)`) : feuille A4 du CV à l'écran, supprimée à l'impression.

`--shadow-color` vaut rgba(17,17,16,.18) le jour et rgba(0,0,0,.5) la nuit. Les modules du circuit ont un flanc décalé dessiné (rectangle #CFCCC5 à +6/+8px) : c'est un volume d'illustration, pas une ombre d'interface.

**Règle du verre rare.** Le flou d'arrière-plan n'existe que sur la barre docée (blur 12px) et les cartes de chapitre posées sur la scène (blur 10px).

## Shapes

- Pilule (999px) pour tout ce qui se presse ou s'étiquette : boutons, bouton de langue, puces, étiquettes, boutons icônes ronds.
- Arrondis moyens pour les surfaces : menu 14px, captures et Gherkin 16px, couvertures 18px, cartes 20 à 22px, carte de chapitre 24px, carte de contact 30px. Lignes de menu 10px, lien d'évitement 10px, focus 6px.
- Filets de 1px (#D8D6D0), pointillés pour le journal, la légende du menu de langue et les cadres de construction ; filet d'encre de 1.5px pour l'arête supérieure du cartouche, l'en-tête du CV et le cadre de la carte de partage.
- Les traits de dessin sont arrondis (caps et joints ronds) ; les cotes sont à 1.5px, le rail à 10px, le rail parcouru à 3px.

**Règle du filet plutôt que l'ombre.** Une carte se détache par un contour intérieur de 1px (`outline: 1px solid var(--line); outline-offset: -1px`), pas par une ombre au repos.

## Components

### Logo, « l'articulation »
Un « skc » minuscule géométrique monoligne (trait 11 pour 85 unités de haut, extrémités rondes) ; une bille vermillon de rayon 8 posée sur l'articulation du k, là où le bras et la jambe rejoignent la tige. Le symbole seul est le k articulé dans une tuile d'encre arrondie (rayon 12.5 sur 48), pour l'onglet et les réseaux. Le logo hérite de `currentColor`, la bille de l'accent du thème. Associé au nom : filet vertical, nom en display 700, titre en body 500 graphite.

### Navigation, le cartouche
Sur l'accueil en grand écran, la barre est un cartouche d'architecte posé au pied du premier écran : 100px de haut, filet d'encre de 1.5px en tête, fond papier, trois cellules séparées par des filets (nom | liens | outils), 48px de marge par cellule, 40px entre les liens. Une ligne fine en haut d'écran porte le logo et « SKC · planche 01 / 11 » en mono. Passé 40 % du premier écran, le cartouche sort par le bas et revient par le haut en barre docée de 60px (fond papier à 86 % et flou) ; il ne traverse jamais la page. Sous la barre docée, une règle graduée (graduations 8px et 40px) porte un repère vermillon qui suit la lecture. Les autres pages et le mobile gardent une barre classique en haut (72px, 60px au défilement). Mobile : bouton menu, feuille plein écran avec liens en display 1.8rem. La barre porte Accueil · Projets · CV · Méthode. Le pied de page ouvre sur un passage du carnet de lecture en grand (display 600, jusqu'à 1.7rem) suivi du lien « Carnet de lecture », puis l'introduction et les colonnes « Explorer » (projets, parcours, méthode, CV) et « Me suivre » (GitHub, LinkedIn, contact), la dernière colonne restant à droite (« Partager » viendra avec le blog), enfin la ligne de base : copyright à gauche, « Mentions légales » et « Confidentialité » à droite. Marges généreuses entre ces bandes. Pendant qu'une page charge ses données, un trait vermillon de 3px avance en haut de la fenêtre (montré passé 120 ms, il se ferme puis s'efface à l'arrivée ; sans animation si le mouvement est réduit).

### Boutons
Le bouton principal est une pilule vermillon en display 700 16px, 16px × 24px, flèche qui glisse de 3px au survol et léger soulèvement (-2px). La petite variante (11px × 18px, 14.5px, sans ombre) sert dans la barre. L'action secondaire (`btn-line`) est la même pilule tracée à l'encre : fond transparent, filet de 1,5px qui fonce au survol ; une seule action pleine par groupe. Sur l'accueil, le premier écran dit la disponibilité en une ligne (point d'état et phrase, lien vers le contact) ; la carte de contact, à l'encre, place les mots à gauche et le tableau des disponibilités à droite (filets comme un cartouche, statut sous l'intitulé sur téléphone). Le lien d'action (`.more-link`) est en display 700 avec la même flèche ; il clôt un chapitre de l'accueil (« Parcours complet », « Découvrir ma méthode ») et accompagne un bouton sur sa ligne. Le focus est un anneau de 3px en vermillon d'encre décalé de 3px, partout.

### Liens au trait de crayon
Les liens textuels (barre, pied de page, liens d'action, `.pencil`) n'ont pas de soulignement : au survol, un double trait de crayon vermillon dessiné à la main se déroule sous le mot (0 à 100 %, 0.45s). Le lien de la page courante garde son trait.

### Sélecteur de langue
Un bouton pilule teinté « FR » avec un chevron qui pivote de 180° à l'ouverture. Le menu (224px, feuille, filet, rayon 14px) pend sous une flèche qui pointe vers le bouton ; légende mono « Langue · Language » sur filet pointillé ; chaque langue nommée dans sa propre langue avec son code ; la bille vermillon marque la langue courante, un cercle vide les autres. S'ouvre au clic, se ferme au clic extérieur ou à Échap (focus rendu au bouton).

### Boutons icônes
Ronds, 40px sur papier appuyé (survol filet), 38px sur une teinte d'encre à 6 % dans la barre (11 % au survol). Icônes en trait de 2px. Désactivé : opacité .35.

### Méthode
Étapes numérotées en mono vermillon d'encre (01 à 08) dans une colonne de 5rem, titre display, texte en graphite, puis « Ce qui en sort » en mono capitales suivi du livrable en encre grasse ; un filet sépare les étapes. La page finit sur la boucle qui ramène la production à la vision, avec une action pleine (les projets) et une secondaire (le contact).

### Carnet de lecture et citation du pied de page
Chaque livre est une carte (filet, rayon 16px) : titre display, auteur et année en graphite, passage en display 500 derrière un filet vermillon de 2px, référence en mono, puis la note du propriétaire. Le livre visé par l'adresse prend un filet vermillon. En tête du pied de page, un passage tiré au hasard entre guillemets vermillon (« » en français, “ ” en anglais), l'auteur et le titre au trait de crayon vers le carnet, séparé du reste par un filet.

### Publications
Sur l'accueil, avant le contact : cartes en grille (réseau et mois en mono capitales, titre, extrait en graphite, lien « Lire sur … »). Des liens, jamais d'intégration ; la section n'existe pas sans publication.

### CV
Une feuille blanche posée sur la table (filet, pas d'ombre), de la largeur du conteneur : en-tête nom, titre en vermillon d'encre, accroche, puis coordonnées publiques en mono ; sections titrées en mono capitales vermillon sur un filet ; chaque entrée en deux colonnes, période et lieu en mono à gauche, titre, organisation et réalisations (puces carrées vermillon) à droite ; technologies en pastilles mono, soulignées en vermillon quand elles mènent à des projets. Au-dessus, hors feuille, les lectures (mêmes pastilles que les filtres des projets) et le bouton d'impression. À l'impression, la feuille seule sur A4, noir sur blanc, 9,5pt, sans entrée coupée.

### Disponibilité
Sous le chapeau du héros, une ligne avec une pastille verte de 9px. Dans la carte de contact, un tableau « Disponibilités » : deux lignes (nouveau poste, mission ou marché), chacune disponible (pastille pleine), à l'écoute (anneau) ou indisponible, avec date de démarrage et périmètre, date de mise à jour, et la note « Même quand je ne suis pas disponible, je lis chaque proposition. ».

### Annotations numérotées
Chaque chapitre et chaque section porte son numéro de planche en mono capitales vermillon d'encre (« 1 · l'interface » … « 7 · la réponse », puis « 8 · écrits », « 9 · retours », « 10 · échos », « 11 · prise de contact »), précédé d'une pastille de 8px qui devient vermillon quand le chapitre est actif. C'est l'index du parcours de la requête, pas un surtitre libre.

### Épigraphes
Une citation courte par chapitre, sous un filet, en display 600 1rem, guillemets « » vermillon d'encre, source en body .84rem graphite. Administrables.

### Blocs Gherkin
Fond schéma, mono 12.5px, mots-clés vermillon nuit, test réussi en vert sur encre, indentation par niveaux de 2ch, vraie syntaxe française.

### Scène du voyage
Le circuit-jouet dessiné en SVG (modules feuille à trait d'encre de 2px, flanc décalé, libellés mono) ; la bille suit le rail au défilement et laisse un trait vermillon parcouru. Outils de dessin par chapitre : lignes de cote sur l'interface, équerre à l'API, compas qui trace le domaine, loupe qui fouille les données puis la trace. Le chapitre domaine bascule en mode schéma (fond encre, traits craie). Au premier passage de la session, des post-it d'event storming se replient dans le circuit (bouton « Passer l'introduction »). La figurine suit le pointeur des yeux et salue.

### Héros qui s'écrit
Le titre boucle sur plusieurs phrases : un crayon les écrit, une gomme les efface, l'écran du circuit tape en même temps, caret vermillon. Toutes les phrases sont posées d'avance dans une même cellule de grille, donc rien ne bouge en dessous ; les lecteurs d'écran reçoivent la première phrase en entier.

### Couvertures d'articles en croquis
Croquis au crayon sur papier calque quadrillé (pas 20px) : boîtes au trait d'encre de 2px, libellés mono, une cote vermillon, une bille. Format 4/3, rayon 18px, soulèvement de -4px au survol.

### Cartes
Projets (rail horizontal à accroche, couverture 16/10), témoignages (grand guillemet français, avatar), publications marquantes (réseau, extrait, statistiques relevées à la main, aucun widget tiers) : feuille, contour intérieur de 1px, rayon 20 à 22px.

### Carte de contact et signature
Une carte d'encre inversée (rayon 30px) : titre, texte, « Au plaisir de vous lire, », puis la signature « Childéric » tracée au crayon en Mrs Saint Delafield (contour qui se dessine en 2.6s, remplissage, trait vermillon dessous), dessinée une fois à l'apparition. Puis les actions et le tableau de disponibilités.

### Pied de page
D'abord la citation du carnet de lecture en bloc aéré pleine largeur (display 500, source, libellé « Carnet de lecture »), une par visite, jamais deux fois de suite. Puis les colonnes (logo, présentation et phrase d'atelier « Dessiné sur papier, forgé en Rust, avec un soin d'artisan. Le code source est ouvert. » ; Explorer ; Partager ; Me suivre). Puis une seule ligne de base : © à gauche, liens légaux à droite.

### Signatures d'interaction
- **Curseurs** : flèche d'encre à pointe vermillon ; flèche vermillon sur ce qui se clique ; réticule de dessinateur au-dessus du circuit, avec coordonnées CAO en mono qui suivent.
- **Sélection** : lavis vermillon à 16 % et trait de crayon vermillon souligné.
- **Barre de défilement** : filet graphite de 11px, encre au survol, vermillon tenu.
- **Calque de construction** (touche D) : grille vermillon 8/40px, cadres pointillés sur chaque boîte, dimensions L × H de la boîte survolée, étiquette « Calque de construction · D pour masquer ».
- **Changement de thème** : une vague d'encre balaie la page du haut vers le bas (View Transitions, `clip-path` polygonal à bord en double sinus, 1.05s).
- **Titre d'onglet** : « 200 OK » au chargement, « ● Requête en attente » quand l'onglet est caché.
- **Console** : un salut en lettres « skc » pour qui ouvre les outils de développement, avec le dépôt, l'astuce de la touche D et un lien de contact.

### Connexion, la séquence
Une feuille et un calque sous la même carte (rayon 30px, contour intérieur, ombre de feuille sur table). À gauche, la feuille porte le formulaire : libellés mono, champs à icône de trait qui suit la saisie (arobase, ou téléphone dès qu'un numéro commence), trois méthodes en pilules à icône dont la choisie porte la bille vermillon, code à six chiffres en mono sur une règle graduée qui se remplit en vermillon. À droite, le calque quadrillé est déchiré le long d'un trait de crayon et porte un diagramme de séquence : trois lignes de vie (vous, skc, et l'identité, la boîte ou l'appareil selon la méthode), des flèches en esquisse grise qui s'encrent quand la connexion les atteint, la bille vermillon qui porte la requête sur la flèche en cours, la flèche refusée en vermillon d'encre « ✕ refusé ». Le diagramme illustre seulement (`aria-hidden`) : le formulaire dit tout. Sous 920px, le calque passe sous la feuille, séparé par un filet d'encre ; sous 560px, les trois méthodes deviennent trois tuiles sur une ligne, l'icône au-dessus du mot.

### Installation, la planche 00
Pleine page, sans en-tête du site, à la hauteur de l'écran : la feuille (54 %) ne défile pas. En haut, son cartouche (logo, « SKC · PLANCHE 00 / MISE EN SERVICE », langue et thème), puis un surtitre « 00 » cerclé de vermillon, le titre souligné au crayon et une phrase d'introduction. Dessous, les quatre étapes en ligne (vous, vous joindre, où, accès) : des bulles de cotation de 40px reliées par un trait pointillé qui s'encre quand l'étape est faite. L'étape en main est une bulle d'encre marquée d'un point vermillon, une étape faite se coche en vert ; seules les étapes atteintes se cliquent. Une seule étape s'affiche à la fois et glisse depuis le côté d'où l'on vient. Champs hauts (52px) à icône de trait, rayon 12px. Un filet sépare la navigation : « Retour » en contour à gauche, « Continuer » en vermillon à droite, « Créer le compte propriétaire » à la dernière étape, avec une roue qui tourne pendant l'envoi. Le téléphone est un champ composé : le bouton de l'indicatif (drapeau, +237, chevron) puis le numéro, dont l'exemple du pays sert de texte indicatif, coché quand il est valide. Le calque (46 %) porte la séquence d'installation : la bille vermillon s'y pose au départ de la première flèche et avance avec elle à chaque étape faite, puis parcourt les flèches à l'envoi. La nomenclature, en cartouche noir, relit la feuille : chaque étape avec ce qui a été saisi (« Ada Lovelace », « Douala, Cameroun »), l'étape en main sur une teinte avec un repère vermillon. Sous 960px, le calque devient un bandeau au-dessus de la feuille, sans nomenclature ; sous 600px, les étapes ne gardent que leurs bulles et disent « Étape 2 sur 4 », et la navigation reste collée en bas de l'écran.

### Combobox
Champ à texte libre dont la place à gauche porte toujours une icône de trait (globe, repère) ou le drapeau du choix fait, si bien que le texte ne bouge jamais. Il déroule une carte de suggestions (rayon 14px, ombre de feuille), vers le bas, ou vers le haut près du bas de l'écran : drapeau, nom, détail en mono à droite (indicatif, région), qui cède la place avant le nom. La ligne en main est teintée, la ligne choisie en gras avec une coche à droite, jamais de filet de côté. Les résultats précédents restent affichés pendant la recherche suivante, et les lignes sont mises à jour plutôt que redessinées. Clavier : flèches, Entrée, Échap ; la liste suit la ligne en main.

Dans le panneau d'invitation, « Retrouver un recruteur » est une combobox de la même famille : à deux lettres, elle propose les recruteurs déjà invités (nom, puis entreprise et e-mail en mono) et le choix remplit les champs, qui restent modifiables ; l'entreprise est une combobox libre qui propose les entreprises connues et garde ce qui est tapé (« Nouvelle entreprise : elle sera retenue »).

### Menu de recherche
Un bouton qui montre le choix fait (drapeau, +237, chevron) et ouvre une carte : un champ de recherche à loupe, puis la liste de tous les choix. Choisir ferme la carte et rend le focus au bouton ; Échap et un clic à côté aussi. Sert à l'indicatif du téléphone.

### Sélecteur de date
Un champ-bouton qui montre la date écrite et une tuile de calendrier à anneaux (en-tête vermillon, jour en mono). Il ouvre une carte, vers le bas ou vers le haut selon la place : titre « Choisir une date » et grande tuile du jour en main, puis une légende entre deux flèches, « décembre 1990 ⌄ », qui bascule entre trois vues dessinées pareil. Les années vont par pages de vingt, quatre par ligne ; les mois douze, trois par ligne ; les jours sont une semaine du lundi, dimanches en vermillon, jours des mois voisins grisés. L'élément en main est une pastille d'encre, l'année, le mois ou le jour courant est souligné au crayon. Une date de naissance s'ouvre sur les années ; choisir une année mène aux mois, un mois aux jours. « Annuler » en contour, « Valider » en vermillon. Flèches pour se déplacer, Page préc./suiv. par mois, Entrée pour choisir.

### Modale, panneau ou en place
Créer ou modifier ne déplie jamais de bloc sous la page. Un formulaire court qui fait une seule chose (nouvelle présentation, prolonger un accès, mot de passe, clé d'accès, codes de secours) s'ouvre en **modale** : le `<dialog>` du navigateur, centré, rayon 22px, filet et ombre de feuille, voile d'encre à 42 %, titre en display 22px, pied filé avec « Annuler » en contour et l'action en vermillon. Un formulaire plus long, ou qui se consulte en gardant la page sous les yeux (inviter un recruteur), glisse en **panneau** depuis la droite. Seule une modification d'un champ dans sa ligne (un titre, un récit) reste **en place**. Échap, le voile et la croix ferment ; le focus revient à ce qui a ouvert.

### Onglets
Les vues d'une même section (les présentations et les invitations d'une candidature, la composition et les invitations d'une présentation) sont des onglets sous l'en-tête : des liens, si bien que l'adresse dit lequel est ouvert, en display gris, le courant à l'encre et souligné d'un trait de 3px ; un compteur en mono dans une pastille `bg-2` quand il est connu. La barre latérale ne garde qu'une entrée par section.

### Listes de l'atelier
Une carte : la barre d'outils (champ de recherche à loupe, puces de filtre avec leur compte), le tableau, puis un pied qui dit le total et porte les pages. Le serveur filtre, trie et découpe ; l'état vit dans l'adresse (`?q=`, `filter`, `sort`, `page`, les valeurs par défaut n'y paraissent pas), si bien qu'un rechargement ou un lien rend la liste telle qu'on l'a laissée ; la frappe y passe après 250 ms, et changer de filtre, d'ordre ou de texte revient à la première page. La barre d'outils ne bouge pas pendant que le serveur répond : seul le tableau attend, sous un squelette la première fois. Les pages : flèches et numéros en mono dans des pastilles, la page courante à l'encre, les pages lointaines résumées par « … », jamais une seule. Une case dessinée (rayon 5px, filet, encre une fois cochée, tiret quand une partie seulement l'est) ouvre chaque ligne ; celle de l'en-tête coche la page. Dès qu'une ligne est cochée, la barre d'outils cède la place au compte et aux actions groupées, en contour vermillon quand elles retirent quelque chose ; une suppression se reprend depuis la notification, un retrait d'accès se confirme d'abord. La sélection ne couvre que la page affichée.

### Select
Jamais le menu natif : un champ-bouton qui montre le choix et un chevron, ouvrant une carte de la même famille que le sélecteur de langue (rayon 14px, ombre de feuille). Chaque option porte un anneau vide, celle choisie la bille vermillon ; la ligne en main est teintée. Clavier de liste : flèches, Début/Fin, une lettre saute à l'option suivante qui la commence, Entrée ou Espace choisit, Échap referme sans choisir.

### Choix segmenté
Pour deux ou trois options qu'on veut voir d'un coup (la langue d'une présentation) : une gélule `bg-2` où l'option pressée est une pastille blanche filée. Groupe radio : les flèches déplacent le choix, Tab quitte le groupe. Au-delà de trois options, un select.

### Infobulle
Les boutons-icônes nomment leur action dans une petite bulle d'encre au survol (après un temps, pour qu'un passage sur la ligne ne la fasse pas clignoter) ou au focus clavier ; Échap la cache. Le nom reste sur le bouton (`aria-label`), la bulle ne fait que le montrer. Jamais l'attribut `title`.

### Notifications et alertes
Les toasts, pilule d'encre en bas de l'atelier : une réussite porte un cercle coché vert et part après cinq secondes ; un échec porte le cercle d'alerte vermillon, un liseré vermillon, et reste jusqu'à ce qu'on le ferme. Trois au plus à la fois. Une action réversible garde sa mèche et « Annuler ». Dans un formulaire, l'erreur est une **alerte** en place : icône et texte, fond vermillon à 9 % ; une information, fond `bg-2`. La couleur n'est jamais seule : toujours l'icône.

### Squelette
Une liste qui charge montre quelques filets gris qui luisent, seulement passé 150 ms pour qu'une réponse rapide ne fasse rien clignoter, immobiles si l'on demande moins de mouvement.

### Projets et études de cas

La liste ouvre sur deux rangées de puces (technologies, puis type de projet), de simples liens : le filtre vit dans l'adresse. Chaque projet est une carte, dessin à gauche, faits à droite (type et période en mono vermillon, titre, accroche, rôle, chiffres clés en grand, technologies en étiquettes mono), toute la carte menant à l'étude. Un filtre vide le dit et propose de le retirer. L'étude ouvre sur un premier écran qui se suffit (titre, accroche, rôle, période, équipe, chiffres, technologies, dessin), puis le récit avec son sommaire numéroté en marge, collant. Les dessins du contenu sont tracés à l'encre (`d-line`), au graphite pointillé (`d-soft`), au vermillon (`d-accent`, `d-dot`), sur papier (`d-paper`), légendés en mono (`d-label`) ou en display (`d-note`) : ils suivent le thème. Le code est sur l'encre du schéma, colorié avec les couleurs des post-it.

### Pages et supports annexes
- **404** : planche « introuvable », un 404 au trait qui se dessine puis se remplit, une ligne de cote, un rail interrompu et la bille tombée.
- **CV A4** : feuille imprimable, en-tête avec filet d'encre, titres de section en mono vermillon, journal en mono, cartouche de pied (nom, planche, langue, date). Aucun numéro de version.
- **Carte de partage** (1200 × 630) : planche quadrillée, nom, titre, rail et bille, cartouche de pied avec disponibilité.

## Do's and Don'ts

### Do:
- **Do** garder le papier à dessin #F7F7F4 et le noir #0D0D0C comme seuls fonds de page, avec le calque quadrillé #EDECE7 / #151513 en bandes alternées.
- **Do** réserver le vermillon (#D7261E, nuit #F0402F) à la bille, à l'action et à la mesure, et passer en vermillon d'encre (#B81F17, nuit #FF6A52) dès qu'il devient texte.
- **Do** annoter en Martian Mono capitales, numéroter les sections comme des planches, mesurer avec des lignes de cote.
- **Do** tracer les gestes de la main (crayon, gomme, signature, trait sous les liens) avec la courbe `cubic-bezier(.16, 1, .3, 1)` et des durées lentes.
- **Do** tout couper sous `prefers-reduced-motion: reduce` : animations et transitions nulles, héros affiché d'emblée, thème changé sans vague, cartouche qui change d'état sans glisser, prologue sauté.
- **Do** appliquer la typographie française : U+00A0 avant « : », U+202F avant ; ? ! % et dans « ».
- **Do** proposer des phrases d'atelier dans l'esprit « fait avec soin, en Rust », toujours reformulées.
- **Do** rendre administrables la disponibilité, les épigraphes, les témoignages et les publications.

### Don't:
- **Don't** utiliser de crème chaude ni de grège : avec un accent rouge, cela fait cliché de site généré.
- **Don't** faire une nuit en bleu de plan (#0C1E31) ni retourner la feuille pour changer de thème : la nuit est noire et le thème change par une vague d'encre.
- **Don't** mettre de lueur ni de néon dans le thème sombre.
- **Don't** utiliser d'interrupteur ou de bascule à deux options côte à côte pour la langue : c'est un menu déroulant.
- **Don't** faire monter puis coller le cartouche à travers la page : il sort par un bord et rentre par l'autre.
- **Don't** remettre de cellule « Planche 01 · Accueil · Éch. » dans le cartouche : trois cellules seulement.
- **Don't** placer la signature dans le pied de page : elle signe la carte de contact.
- **Don't** afficher de numéro de version, ni de statut « Service opérationnel », dans un message visible du visiteur.
- **Don't** poser la bille du logo au bout du c (on lit un signe degré) ni la détacher de la tige (on lit « s|<c »).
- **Don't** employer de métaphore de bâtiment ou de ville : l'architecte est un architecte logiciel.
- **Don't** reprendre la palette, la pièce ou l'hologramme du portfolio de référence : on en garde l'esprit seulement.
- **Don't** utiliser Bricolage Grotesque, Hanken Grotesk ni Sora, ni Mrs Saint Delafield ailleurs que dans la signature.
- **Don't** intégrer de widget de réseau social tiers, ni inventer de témoignage, de logo ou de chiffre.
- **Don't** ajouter de surtitre libre au-dessus d'un titre : seules les annotations numérotées du parcours ont ce rôle.
