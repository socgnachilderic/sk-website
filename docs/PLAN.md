# Plan : site personnel de SOCGNA Childéric

> PRD source : `docs/PRD.md`

Les phases 1 à 10 forment la première mise en ligne, utile aux recruteurs.
Chaque phase traverse toutes les couches (schéma, domaine, cas d'usage, server
functions, interface, tests) et se démontre seule.

## Décisions architecturales

Décisions durables qui s'appliquent à toutes les phases :

- **Adresses** : la langue ouvre chaque adresse ; les segments sont en anglais
  dans les deux langues (décision du 16 décembre 2026, qui remplace les
  segments traduits).
  Une table de routes typée produit les deux langues : aucun chemin n'est écrit
  en dur, et changer de langue garde la page.

  | Page | Français | Anglais |
  |---|---|---|
  | Accueil | `/fr` | `/en` |
  | Méthode | `/fr/method` | `/en/method` |
  | Projets, étude de cas | `/fr/projects`, `/fr/projects/{slug}` | `/en/projects`, `/en/projects/{slug}` |
  | Technologie | `/fr/technologies/{slug}` | `/en/technologies/{slug}` |
  | CV public | `/fr/resume` | `/en/resume` |
  | Présentation d'un recruteur | `/fr/presentation/{id}` | `/en/presentation/{id}` |
  | Articles, ateliers | `/fr/articles/{slug}`, `/fr/workshops/{slug}` | `/en/articles/{slug}`, `/en/workshops/{slug}` |
  | Carnet de lecture | `/fr/reading` | `/en/reading` |
  | Contact | `/fr/contact` | `/en/contact` |
  | Connexion, compte | `/fr/sign-in`, `/fr/account` | `/en/sign-in`, `/en/account` |
  | Espace client | `/fr/client-space` | `/en/client-space` |
  | Administration | `/fr/admin/…` | `/en/admin/…` |

  - `/` redirige vers la langue retenue, sinon vers celle du navigateur.
  - Les liens de connexion, d'invitation et de retour OAuth n'ont pas de langue
    (`/auth/…`) et redirigent vers la langue du compte.
  - Le PDF d'une page est servi à son adresse suivie de `/pdf`.
  - Les fichiers statiques ont des noms hachés et un cache immuable.
- **Contextes** (un crate par couche, dépendances vers l'intérieur) :
  - `identity` : comptes, passkeys, codes de secours, sessions, droits d'accès,
    invitations, liens de connexion, comptes GitHub et Google liés ;
  - `resume` : profil du propriétaire, disponibilités, catalogue,
    présentations ;
  - `portfolio` : études de cas, technologies ;
  - `blog` et `workshop` : articles, ateliers, thèmes, commentaires ;
  - `client` : organisations, projets clients, phases, tâches, messages,
    documents, retours ;
  - `site` : pages éditables, citations, carnet de lecture, publications
    sociales, événements saisonniers.
- **Schéma** :
  - identifiants UUID, dates en `timestamptz` (UTC) ;
  - un contenu bilingue = un élément et une traduction par langue, unique par
    couple (élément, langue) ;
  - le texte riche est un document de blocs typé (JSONB, avec un numéro de
    version de format), rendu en HTML et en PDF par le serveur ;
  - la visibilité est une règle du noyau partagé, filtrée côté serveur :
    public, restreint (tous les recruteurs, tous les clients, une invitation,
    une organisation) ou privé ;
  - une présentation envoyée est copiée en instantané immuable ;
  - les consultations et l'historique des actions sont des événements ajoutés,
    jamais modifiés ;
  - les fichiers sont décrits en base, leur contenu va dans le stockage objet ;
  - les migrations déjà appliquées ne sont jamais modifiées : la table `users`
    devient des comptes, et le superutilisateur le droit « propriétaire », par
    de nouvelles migrations.
- **Modèles clés** :
  - `Account`, `Passkey`, `RecoveryCode`, `Session`, `Grant` (propriétaire,
    recruteur, membre d'une organisation cliente, membre), `Invitation`,
    `LoginLink` ;
  - `OwnerProfile`, `Availability`, `CatalogueItem` (expérience, formation,
    compétence, certification), `Angle`, `Presentation`,
    `PresentationSnapshot`, `ViewEvent` ;
  - `CaseStudy`, `Technology` ;
  - `Article`, `Workshop`, `Theme`, `Comment` ;
  - `Quote`, `ReadingEntry`, `SocialPost`, `SitePage`, `SeasonalEvent` ;
  - `Organisation`, `ClientProject`, `PhaseRun`, `Task`, `Message`,
    `Document`, `Feedback`, `ActivityEvent`.
- **Authentification et autorisation** :
  - l'authentification est intégrée en Rust, sans fournisseur d'identité
    externe ni cryptographie maison ;
  - session en base, cookie `HttpOnly`, `Secure`, `SameSite=Lax` ;
  - tout compte se connecte avec son email ou son téléphone, puis un mot de
    passe, un code reçu ou une passkey (décision du 16 décembre 2026) ; GitHub
    et Google viendront s'ajouter ;
  - un lien de connexion est à usage unique, valable 15 minutes, et les
    demandes sont limitées par adresse et par heure ;
  - les droits sont vérifiés dans les cas d'usage, jamais seulement dans
    l'interface.
- **Services tiers**, chacun derrière un port avec une doublure en mémoire pour
  les tests :
  - e-mail transactionnel : Brevo en production, journal en développement ;
  - stockage objet compatible S3 en production, disque en local ;
  - connexion GitHub et Google ;
  - PDF et figures : Typst (PDF, SVG) ; formules en MathML côté serveur ;
    coloration du code côté serveur.
- **Langues** : les chaînes de l'interface sont compilées dans le binaire pour
  les deux langues ; une chaîne manquante fait échouer un test.
- **3D** :
  - three.js, chargé à la demande sur l'accueil seulement, derrière une
    frontière `wasm-bindgen` réduite (monter, jouer, regarder, thème, libérer) ;
  - le personnage est produit par un script Blender versionné, gltfpack et
    esbuild, avec des outils figés et vérifiés, sans Node ;
  - une image fixe s'affiche d'abord, puis la 3D prend le relais.
- **Contenus avant l'éditeur** : jusqu'à la phase 12, `sk-cli` importe les
  études de cas, le catalogue et les citations depuis des fichiers Markdown et
  YAML. Ces fichiers sont tenus hors du dépôt public et convertis dans le
  format de blocs. Un import répété met à jour les éléments par slug, sans
  doublon. L'éditeur reprend ensuite ces documents tels quels.
- **Exploitation** :
  - conteneurs Docker sur un VPS, avec PostgreSQL et HTTPS automatique ;
  - déploiement continu depuis `main` ;
  - sauvegarde quotidienne hors site ;
  - compression brotli.
- **Budgets** :
  - texte de l'accueil en moins de 2 s sur mobile 4G ;
  - 3D au plus 3 Mo, code compris, chargée en moins de 5 s en 4G, à au moins
    30 images par seconde ;
  - au moins 95/100 en accessibilité et en référencement sur les pages
    publiques.

---

## Phase 1 : Coquille bilingue en production

**User stories** : US-1 (identité), US-6, US-7, US-10, US-11, US-12

### Ce qu'on livre

Le site répond sur son domaine, en HTTPS, en français et en anglais :
- `/` mène à la langue du visiteur, et le menu déroulant change de langue sans
  quitter la page ;
- l'identité visuelle validée est en place : polices, palette encre, papier et
  vermillon, thème clair ou sombre retenu, passage par une vague d'encre ;
- l'accueil présente le propriétaire (nom, titre, accroche) depuis la base ;
- une adresse inconnue mène à la page d'erreur dessinée ;
- un lien partagé affiche un aperçu soigné ;
- chaque push sur `main` déploie le site, et la base est sauvegardée chaque
  jour hors du serveur.

### Critères d'acceptation

- [ ] `/` redirige vers `/fr` ou `/en` selon le navigateur, puis selon le choix retenu du visiteur.
- [ ] Changer de langue garde la page ; toutes les chaînes de l'interface existent dans les deux langues (un test échoue sinon).
- [ ] Le thème choisi est retenu à la visite suivante, sans flash du mauvais thème au chargement.
- [ ] Une adresse inconnue renvoie la page d'erreur dessinée avec le statut HTTP 404 et un lien vers l'accueil.
- [ ] Un lien partagé affiche un aperçu avec le nom et le titre (vérifié par un validateur Open Graph).
- [ ] Le texte de l'accueil s'affiche en moins de 2 s sur mobile 4G ; accessibilité et référencement d'au moins 95/100.
- [ ] Aucun message visible des visiteurs ne mentionne de numéro de version.
- [ ] Un push sur `main` déploie le site ; une sauvegarde a été restaurée avec succès au moins une fois.

## Bloquée par

Aucune — démarrable immédiatement.

---

## Phase 2 : Propriétaire connecté et disponibilités

**User stories** : US-34, US-35, US-4, US-5, US-1 (disponibilité), US-7 (disponibilité dans l'aperçu)

### Ce qu'on livre

Les utilisateurs existants deviennent des comptes ; le superutilisateur créé par
la CLI devient le propriétaire. Le propriétaire enregistre sa première passkey
grâce à un lien à usage unique émis par `sk-cli`. Il se connecte ensuite par
passkey seulement et imprime ses codes de secours.

Une administration protégée lui permet de régler ses deux disponibilités
(« nouveau poste », « mission ou marché ») : disponible, à l'écoute ou
indisponible. L'accueil les affiche avec leur date de mise à jour et rappelle
que toute proposition est lue.

### Critères d'acceptation

- [ ] Les données existantes sont migrées sans perte ; les migrations déjà appliquées sont intactes.
- [ ] Sans session de propriétaire, les pages et les server functions d'administration sont refusées (tests d'autorisation).
- [ ] Le propriétaire se connecte par passkey ; un code de secours ne sert qu'une fois.
- [ ] Une disponibilité modifiée apparaît aussitôt sur l'accueil et dans l'aperçu de partage, avec sa date.

## Bloquée par

- Phase 1

---

## Phase 3 : Accueil « voyage d'une requête »

**User stories** : US-2 (sans la 3D)

### Ce qu'on livre

L'accueil reprend la maquette validée :
- une planche d'architecte au papier quadrillé ;
- au défilement, une bille parcourt le circuit (interface, API, domaine,
  données, retour, réponse), et chaque étape présente une facette du métier ;
- le titre s'écrit et s'efface au crayon ;
- chaque étape porte une citation importée, avec son auteur, son œuvre et sa
  date ;
- sur ordinateur, la barre de navigation repose en cartouche au bas du premier
  écran ;
- la carte de contact se termine par la signature.

### Critères d'acceptation

- [ ] Le défilement fait avancer la bille d'étape en étape, dans les deux langues.
- [ ] Avec « réduire les animations », le titre reste fixe et la bille passe d'une étape à l'autre sans mouvement continu.
- [ ] Chaque citation affiche son auteur, son œuvre et sa date, et précise si elle est traduite.
- [ ] Tout le contenu reste lisible et navigable au clavier ; accessibilité d'au moins 95/100.
- [ ] Le rendu est fidèle à la maquette validée, sur mobile comme sur ordinateur.

## Bloquée par

- Phase 1

---

## Phase 4 : Personnage 3D sur l'accueil

**User stories** : US-2, US-8, US-9

### Ce qu'on livre

Le pipeline du personnage quitte le prototype pour rejoindre la chaîne de
construction du site, avec des fichiers aux noms hachés. Sur l'accueil, l'image
fixe du personnage s'affiche avec le texte. three.js et le modèle se chargent
ensuite et prennent le relais.

Le personnage :
- suit le pointeur du regard ;
- change d'animation selon l'étape du voyage (repos, salut à l'arrivée, frappe
  au clavier quand on parle de code) ;
- suit le thème.

L'image fixe reste seule si le visiteur économise ses données, si sa connexion
est lente, si son appareil n'a pas WebGL ou s'il a demandé de réduire les
animations. Le colophon crédite la tête du personnage.

### Critères d'acceptation

- [ ] La 3D pèse au plus 3 Mo code compris (le prototype en pèse 478 Kio), se charge en moins de 5 s en 4G et tourne à au moins 30 images par seconde sur le téléphone du propriétaire.
- [ ] Le texte de l'accueil s'affiche toujours en moins de 2 s : la 3D ne bloque jamais la lecture.
- [ ] Sans WebGL, avec l'économie de données, sur connexion lente ou avec la réduction des animations, l'image fixe reste seule, sans erreur dans la console.
- [ ] Quitter l'accueil libère la scène : aucune fuite de mémoire après plusieurs allers-retours.
- [ ] Le colophon crédite « Base Mesh – 01 » de Ncubate Studios (CC BY 4.0).
- [ ] La construction refait le personnage depuis le script, avec des outils figés et vérifiés.

## Bloquée par

- Phase 3

---

## Phase 5 : Études de cas

**User stories** : US-13, US-14, US-15, US-16, US-17, US-18

### Ce qu'on livre

`sk-cli` importe les études de cas depuis leurs fichiers. La liste des projets
se filtre par technologie et par type, et dit clairement quand rien ne
correspond.

Une étude de cas montre d'abord le niveau 1 : visuel, accroche, rôle, période,
équipe, chiffres clés, trois à cinq technologies. Vient ensuite le niveau 2 :
contexte, contribution personnelle, architecture, décisions et alternatives,
difficultés, résultats. Il comprend des extraits de code colorés et des schémas.

Chaque technologie a une page qui liste ses projets.

### Critères d'acceptation

- [ ] Réimporter un fichier modifié met à jour l'étude de cas, sans doublon.
- [ ] Le niveau 1 tient dans le premier écran, sur ordinateur comme sur mobile.
- [ ] Le filtre figure dans l'adresse, qui peut donc se partager.
- [ ] Un filtre sans résultat affiche un message clair et un moyen de le retirer.
- [ ] Une technologie mène à tous ses projets, dans les deux langues.

## Bloquée par

- Phase 1

---

## Phase 6 : Catalogue du parcours et CV public

**User stories** : US-20, US-21, US-32, US-33

### Ce qu'on livre

Le contexte `resume` porte le profil du propriétaire et son catalogue :
expériences, formations, compétences et certifications. Une même expérience
peut avoir plusieurs descriptions selon l'angle (backend, DevOps,
encadrement…).

Le catalogue s'importe par `sk-cli` et se corrige dans l'administration. Le CV
public existe dans les deux langues et s'imprime proprement sur A4. Compétences
et technologies des études de cas sont liées dans les deux sens.

### Critères d'acceptation

- [ ] Une expérience saisie une fois sert au CV public et peut porter plusieurs descriptions par angle.
- [ ] Le CV imprimé ou enregistré en PDF tient proprement sur A4 : aucun élément d'interface, aucune entrée coupée.
- [ ] Une compétence mène aux projets de la technologie correspondante, et inversement.
- [ ] Le profil de l'accueil provient du contexte `resume`.

## Bloquée par

- Phase 2
- Phase 5 (pour lier compétences et technologies)

---

## Phase 7 : Présentations et invitation d'un recruteur

**User stories** : US-22, US-23, US-24, US-25, US-26, US-28, US-30, US-31, US-36, US-38, US-39

### Ce qu'on livre

**Côté propriétaire.**
- Il compose une présentation dans l'administration : titre, accroche, langue,
  éléments du catalogue et projets choisis, ordre, angle ou texte propre à
  chaque élément.
- Il peut la dupliquer.
- Il invite un recruteur avec une date d'expiration (60 jours par défaut).
  L'envoi fige la présentation.
- Il peut révoquer ou prolonger l'accès.

**Côté recruteur.**
- Il reçoit un e-mail qui précise que ses consultations sont enregistrées.
- Un clic ouvre sa présentation et crée son compte, sans mot de passe.
- Il revient ensuite par lien magique ou par passkey.
- Une invitation inutilisée expire après 14 jours.
- Un accès expiré ou révoqué affiche un message clair qui indique comment
  recontacter le propriétaire.

Une même personne garde un seul compte, quels que soient ses rôles.

### Critères d'acceptation

- [ ] Une présentation pour une nouvelle candidature se prépare en moins de 15 minutes à partir d'un catalogue rempli (chronométré).
- [x] Modifier le catalogue après l'envoi ne change rien à ce que voit le recruteur.
- [x] Le recruteur ouvre sa présentation en un clic depuis l'e-mail, sans créer de mot de passe.
- [x] Un lien expiré ou déjà utilisé propose d'en recevoir un nouveau ; les demandes sont limitées par adresse et par heure.
- [x] Une révocation coupe l'accès immédiatement ; une prolongation le rétablit.
- [x] Un recruteur n'accède qu'à sa propre présentation (tests d'autorisation sur les cas d'usage, que les server functions appellent).

## Bloquée par

- Phase 5
- Phase 6

---

## Phase 7 bis : Cadre de l'administration

**User stories** : US-93 (cadre du premier tableau de bord)

Ajoutée le 18 décembre 2026 : les pages d'administration réutilisaient la
feuille étroite de la connexion, sans navigation ni vue d'ensemble. Maquette
validée : `docs/admin-preview.html`.

### Ce qu'on livre

Livrée en quatre étapes, chacune démontrable et commitée seule.

1. **Le cadre.** Toutes les pages du propriétaire sous `/{lang}/admin/…`
   partagent une disposition :
   - une barre latérale à l'encre, la « nomenclature » : Tableau de bord ·
     Candidatures (présentations, invitations, recruteurs) · Parcours
     (catalogue du CV, profil) · Portfolio (études de cas, technologies) ·
     Contenus (carnet de lecture, épigraphes, articles) · Réglages
     (disponibilités, compte et sécurité) ; la section courante porte la bille
     vermillon, une section pas encore livrée est marquée « bientôt » ;
   - elle se replie en rail d'icônes (choix retenu) et devient un tiroir sur
     téléphone ;
   - une barre du haut en cartouche : fil d'Ariane, « Voir le site », langue,
     thème, et une règle graduée qui suit la lecture ;
   - le compte en bas de la barre : nom, rôle, menu (compte et sécurité,
     déconnexion).
   `/{lang}/admin` devient le tableau de bord du propriétaire ; un recruteur y
   est mené à son compte. La connexion et l'installation gardent leur feuille.
2. **Le tableau de bord sur les données réelles** : le circuit des
   candidatures (composées, envoyées, ouvertes, relues), « À faire » (lecture
   récente, accès qui expire, lien jamais ouvert, présentation jamais
   envoyée, disponibilité non déclarée), le journal des invitations et des
   visites, et l'état du site (disponibilité, études de cas, catalogue,
   carnet).
3. **Les composants d'administration et les pages existantes remises dans le
   cadre** : en-tête de page avec ses actions, tableau (filtre, tri), panneau
   latéral, notifications avec annulation, état vide ; la liste des
   présentations en tableau, l'éditeur pleine largeur avec le catalogue et
   l'aperçu de ce que lira le recruteur, une page Invitations avec la règle
   d'accès de chacune, l'invitation dans un panneau latéral.
4. **Le mouvement et la navigation au clavier** : transitions de vue entre
   les écrans, accordéons sur leur vraie hauteur, palette de commandes
   (`Ctrl K`) et raccourcis, le tout coupé par la réduction des animations.

### Critères d'acceptation

- [x] Chaque page d'administration du propriétaire s'affiche dans le cadre, et la section courante y est marquée.
- [x] Le repli de la barre est retenu d'une visite à l'autre ; sur un écran de téléphone, la barre s'ouvre en tiroir et aucune page ne défile horizontalement.
- [x] Un recruteur ne voit jamais le cadre du propriétaire.
- [x] Chaque élément « À faire » mène à l'action correspondante.
- [x] Tout est utilisable au clavier, et rien ne bouge avec la réduction des animations.

## Bloquée par

- Phase 7

---

## Phase 8 : Suivi des consultations

**User stories** : US-29, US-93 (premier tableau de bord)

### Ce qu'on livre

Chaque consultation d'un recruteur est enregistrée : pages vues, projets
ouverts, et téléchargement du PDF une fois la phase 9 livrée. Le tableau de
bord du propriétaire liste ses invitations, de la plus récemment consultée à
la plus ancienne, avec l'historique de chacune.

La fréquentation du site public est mesurée sans suivre personne : des
compteurs agrégés par jour (pages vues, page lue, provenance par grande
famille, tranche horaire), incrémentés côté serveur. Ils nourrissent les
graphes du tableau de bord (fréquentation, provenances, pages, heures de
lecture).

### Critères d'acceptation

- [x] Chaque invitation montre les pages consultées, les projets ouverts et la date de dernière visite (le téléchargement du PDF arrive avec la phase 9).
- [x] Les visites du propriétaire lui-même ne sont pas comptées.
- [x] Les visiteurs anonymes ne sont comptés qu'en agrégats par jour : aucun cookie, aucune adresse IP, aucun identifiant ni empreinte, aucune ligne par visiteur ; la provenance n'est gardée que par famille (recherche, réseau, lien direct, autre site), jamais l'adresse complète.
- [x] Les robots, les pages privées et les visites du propriétaire ne sont pas comptés.
- [x] La page de confidentialité décrit ces compteurs, dans les deux langues.
- [x] Le tableau de bord met en avant les invitations consultées récemment.

## Bloquée par

- Phase 7 bis

---

## Phase 9 : PDF d'une présentation

**User stories** : US-27

### Ce qu'on livre

Le recruteur télécharge sa présentation en PDF. Typst le compose côté serveur, à
partir du contenu figé, dans la langue de la présentation et avec l'identité
visuelle du site.

### Critères d'acceptation

- [x] Le PDF reprend le contenu figé, même après une modification du catalogue.
- [x] Il est fidèle à la page : mêmes sections, même ordre, mêmes textes.
- [x] Son texte est sélectionnable et ses liens fonctionnent.
- [x] Le téléchargement apparaît dans l'historique de l'invitation.

## Bloquée par

- Phase 7

---

## Phase 10 : Contenus restreints

**User stories** : US-19, US-42, US-43, US-44

### Ce qu'on livre

Le propriétaire règle la visibilité de chaque contenu et de chaque section :
public, restreint ou privé. Le filtrage se fait côté serveur partout : pages,
listes, plan du site, aperçus de partage, réponses des server functions. Les
coordonnées ne sont visibles que des recruteurs et des clients. Un recruteur
invité voit les sections d'un projet qui lui sont réservées (code, nom du
client). L'audience « une organisation » devient utilisable avec la phase 18.

### Critères d'acceptation

- [x] Pour qui n'y a pas accès, un contenu restreint n'apparaît nulle part : ni liste, ni plan du site, ni référencement, ni réponse de server function.
- [x] Une adresse vers un contenu inaccessible renvoie la même page 404 qu'un contenu inexistant.
- [x] Les coordonnées n'apparaissent qu'aux recruteurs et aux clients connectés (le téléphone ; l'adresse e-mail et LinkedIn restent publics, avec l'accord du propriétaire et pour les mentions légales).
- [x] Un recruteur invité voit les sections qui lui sont réservées, et seulement celles-là (`{.restricted}` sur un titre de niveau 2 ; des publics plus fins, par invitation ou par organisation, viendront avec la phase 18).

## Bloquée par

- Phase 7

---

## Phase 11 : Méthode, carnet de lecture et citations

**User stories** : US-3, US-58, US-59, US-60

### Ce qu'on livre

- Une page Méthode décrit la conduite d'un projet, du besoin à la production.
- Le carnet de lecture présente les livres lus et le passage retenu de chacun.
- En bas de chaque page, une citation du carnet change d'une visite à l'autre.
- L'accueil met en avant quelques publications marquantes des réseaux sociaux.

Ces contenus sont importés par `sk-cli` ; ils deviennent éditables à la
phase 14.

### Critères d'acceptation

- [x] La page Méthode est accessible depuis la navigation, dans les deux langues.
- [x] La citation du pied de page change d'une visite à l'autre et renvoie à son livre dans le carnet.
- [x] Les publications sociales s'affichent sans script tiers ni pistage.

## Bloquée par

- Phase 1

---

## Phase 12 : Éditeur par blocs et articles

**User stories** : US-45, US-49, US-51, US-52, US-53, US-56

### Ce qu'on livre

Un éditeur visuel par blocs, écrit en Leptos : le texte s'y affiche déjà mis en
forme, avec des raccourcis de saisie. Il gère les titres, les listes, les
images (stockage objet) et le code. Les documents importés jusque-là s'y
ouvrent tels quels.

Les articles s'écrivent en brouillon privé, se publient, se traduisent et se
classent par thème. Certains peuvent être mis à la une de l'accueil. Le
visiteur est prévenu quand un contenu n'existe pas dans sa langue.

### Critères d'acceptation

- [x] Ce que montre l'éditeur correspond au rendu publié (tests de rendu sur les mêmes documents).
- [x] Un brouillon n'est visible que du propriétaire.
- [x] Un article sans traduction le signale et propose l'autre langue.
- [x] Les articles se parcourent par thème ; ceux mis à la une apparaissent sur l'accueil.
- [x] Une étude de cas importée s'ouvre et se modifie dans l'éditeur sans perte.
- [x] L'éditeur s'utilise entièrement au clavier.

## Bloquée par

- Phase 2

---

## Phase 13 : Blocs techniques et ateliers

**User stories** : US-46, US-47, US-48, US-50

### Ce qu'on livre

L'éditeur gagne de nouveaux blocs, chacun rendu à sa place pendant l'édition :
- formules (MathML) ;
- figures et diagrammes Typst (SVG) ;
- encadrés : note, avertissement, exercice ;
- blocs d'étude de cas : chiffre clé, décision technique, avant/après,
  chronologie, carte de technologie.

Une figure trop lourde est signalée avant publication. Les ateliers se publient
comme les articles.

### Critères d'acceptation

- [x] Chaque bloc technique garde sa source et montre son rendu pendant l'édition.
- [x] Une figure au-delà du seuil de poids est signalée et ne peut pas être publiée en l'état.
- [x] Les études de cas utilisent les blocs dédiés (disponibles dans leur
  éditeur ; les textes déjà en ligne restent au propriétaire de les reprendre).
- [x] Les ateliers se parcourent par thème, comme les articles.

## Bloquée par

- Phase 12

---

## Phase 14 : Pages et citations éditables

**User stories** : US-55, US-57

### Ce qu'on livre

Le même éditeur permet de modifier les pages du site : textes des étapes de
l'accueil, à propos, services, Méthode. La bibliothèque de citations se gère
dans l'administration (texte, auteur, œuvre, date, traduction), et chaque
citation peut être associée à une étape de l'accueil. Le carnet de lecture et
les publications sociales deviennent éditables.

S'y ajoute la saisie du CV dans l'administration (demandée au lancement de la
phase) : profil, expériences, formations, compétences, groupes, certifications
et angles, dans les deux langues.

### Critères d'acceptation

- [x] Modifier le texte d'une étape de l'accueil le met à jour sans déploiement.
- [x] Une citation se crée, se traduit et s'associe à une étape depuis l'administration.
- [x] La structure du voyage (étapes, circuit) reste fixée par le code ; seul le contenu est éditable.

## Bloquée par

- Phase 12
- Phase 3

---

## Phase 15 : Membres et compte

**User stories** : US-37, US-40, US-41

### Ce qu'on livre

Un visiteur devient membre par un lien reçu par e-mail ou par son compte GitHub
ou Google. Chaque utilisateur gère son compte : nom affiché, langue, passkeys,
notifications. Il peut exporter ses données ou supprimer son compte.

### Critères d'acceptation

- [x] L'inscription fonctionne par e-mail, par GitHub et par Google ; une même adresse ne crée qu'un compte.
- [x] L'export rassemble toutes les données personnelles du compte dans un format lisible.
- [x] La suppression efface le compte et anonymise ce qui en reste visible.
- [x] Le compte du propriétaire ne peut pas être supprimé depuis l'interface.

## Bloquée par

- Phase 2
- Phase 7

---

## Phase 16 : Commentaires et modération

**User stories** : US-61, US-62, US-63, US-64, US-65, US-66, US-67, US-68, US-69

### Ce qu'on livre

Les membres commentent les articles et les ateliers en Markdown restreint
(texte, liens, code, formules), avec un seul niveau de réponse :
- le premier commentaire d'un nouveau membre attend une validation, puis les
  suivants sont publiés directement ;
- un commentaire reste modifiable 15 minutes, puis il est figé avec la mention
  « modifié » ;
- un membre publie au plus 10 commentaires par heure, et un message lui dit
  quand il pourra recommenter.

Chacun peut signaler un commentaire. Le propriétaire valide, masque ou supprime
un commentaire, et peut bloquer un membre. L'auteur d'un commentaire est prévenu
par e-mail quand quelqu'un lui répond. Un visiteur non connecté est invité à
devenir membre.

### Critères d'acceptation

- [x] Images et HTML sont refusés ; code et formules sont rendus.
- [x] Le nouveau membre est informé que son premier commentaire attend une validation.
- [x] Après 15 minutes, un commentaire n'est plus modifiable et porte la mention « modifié » s'il l'a été.
- [x] Le 11e commentaire de l'heure est refusé, avec l'heure de la prochaine possibilité.
- [x] Un membre bloqué ne peut plus commenter ; ses commentaires masqués ne sont plus visibles du public.

## Bloquée par

- Phase 15
- Phase 12

---

## Phase 17 : PDF des articles et des ateliers

**User stories** : US-54

### Ce qu'on livre

Un lecteur télécharge un article ou un atelier en PDF, composé par Typst à
partir du même document de blocs, formules et figures compris.

### Critères d'acceptation

- [x] Le PDF contient tous les blocs de l'article, formules et figures compris.
- [x] Il est produit dans la langue de la page.
- [x] Un contenu restreint n'est téléchargeable que par qui peut le lire.

## Bloquée par

- Phase 12
- Phase 9

---

## Phase 18 : Contact et ouverture d'un espace client

**User stories** : US-70, US-71, US-72, US-83

### Ce qu'on livre

Un prospect décrit son besoin dans le formulaire de contact, et la demande
arrive dans l'administration. Si le propriétaire l'accepte, il crée
l'organisation cliente et invite ses interlocuteurs, par le même mécanisme
d'invitation que les recruteurs. Un interlocuteur peut ensuite inviter ses
collègues. Un client sans projet en cours voit un espace qui le lui dit et lui
propose de contacter le propriétaire.

### Critères d'acceptation

- [x] Une demande de contact arrive dans l'administration et le propriétaire en est prévenu par e-mail.
- [x] Accepter une demande crée l'organisation et envoie les invitations ; la refuser prévient le prospect.
- [x] Un interlocuteur invite un collègue, qui rejoint la même organisation.
- [x] Un client ne voit jamais les données d'une autre organisation (tests d'autorisation).

## Bloquée par

- Phase 7

---

## Phase 19 : Phases d'un projet client

**User stories** : US-73, US-74, US-75

### Ce qu'on livre

Le client suit son projet sur une frise des phases : analyse des besoins,
analyse, conception, développement, tests, déploiement, maintenance,
accompagnement, clôture.

Le propriétaire peut arrêter la collaboration à n'importe quelle phase, puis la
reprendre à une autre. Une reprise commence par un état des lieux, et la frise
garde l'historique des arrêts et des reprises. Le client valide les livrables à
la fin de chaque phase.

### Critères d'acceptation

- [x] La frise montre la phase en cours et l'historique des arrêts et des reprises.
- [x] Une reprise commence par un état des lieux.
- [x] Une phase ne se clôt qu'après la validation de ses livrables par le client, qui reste datée dans l'historique.

## Bloquée par

- Phase 18

---

## Phase 20 : Kanban du propriétaire

**User stories** : US-76

### Ce qu'on livre

Le propriétaire organise les tâches de chaque projet client sur un tableau
kanban.

### Critères d'acceptation

- [x] Les tâches se créent, se déplacent entre colonnes et se réordonnent, à la souris comme au clavier.
- [x] Le tableau reste utilisable sur téléphone.

## Bloquée par

- Phase 18

---

## Phase 21 : Messagerie et notifications

**User stories** : US-77, US-82

### Ce qu'on livre

Le client et le propriétaire échangent des messages, un fil par projet. Chaque
événement important (nouveau message, phase à valider, document déposé)
déclenche un e-mail ; les messages rapprochés sont regroupés en un seul envoi.
L'historique des actions du projet est consultable.

### Critères d'acceptation

- [x] Plusieurs messages rapprochés ne déclenchent qu'un e-mail.
- [x] Chaque utilisateur choisit les notifications qu'il reçoit.
- [x] L'historique liste toutes les actions du projet, avec leur auteur et leur date.

## Bloquée par

- Phase 18

---

## Phase 22 : Documents versionnés

**User stories** : US-78

### Ce qu'on livre

Le client et le propriétaire consultent et déposent des documents (cahier des
charges, maquettes, comptes rendus). Chaque dépôt crée une nouvelle version, et
les versions précédentes restent accessibles.

### Critères d'acceptation

- [x] Déposer un document existant crée une version, sans écraser la précédente.
- [x] Le téléchargement passe par une autorisation : une adresse ne donne jamais accès au document d'une autre organisation.
- [x] La taille et le type des fichiers sont limités.

## Bloquée par

- Phase 18

---

## Phase 23 : Retours clients et témoignages

**User stories** : US-79, US-80, US-81

### Ce qu'on livre

Le client laisse un retour sur la collaboration. Le propriétaire peut le publier
comme témoignage, que les membres peuvent commenter. Avec l'accord du client, un
projet client devient une étude de cas.

### Critères d'acceptation

- [x] Un retour n'est publié qu'avec l'accord explicite de son auteur, qui reste enregistré.
- [x] Un témoignage publié se commente comme un article.
- [x] Une étude de cas tirée d'un projet client conserve l'accord du client et masque ce qu'il a demandé de garder privé.

## Bloquée par

- Phase 19
- Phase 16
- Phase 5

---

## Phase 24 : Événements saisonniers

**User stories** : US-84, US-85, US-86, US-87, US-90, US-91, US-92

### Ce qu'on livre

**Créer un événement.** Le propriétaire part d'un modèle (Noël, Saint-Valentin,
fête du travail, Pâques, fête des mères, nouvel an) ou d'une page blanche.

**Le programmer.** La période est une date fixe chaque année, une date calculée
ou une date ponctuelle. Les dates basculent à minuit dans le fuseau choisi.

**Le gérer.** Il peut modifier un événement, l'activer ou le désactiver, le
dupliquer ou le supprimer, restaurer un modèle supprimé, ou forcer l'affichage
immédiat d'un événement.

**Le prévisualiser.** Il simule une date pour voir le site tel qu'il apparaîtra.

**Ce que voit le visiteur.** Une priorité départage deux événements qui se
chevauchent. Le visiteur voit un bandeau bilingue et une couleur d'accent ; il
peut fermer le bandeau, qui ne revient pas pendant le même événement.

### Critères d'acceptation

- [ ] Les dates calculées (Pâques, fête des mères selon le pays) sont justes sur plusieurs années (tests).
- [ ] Seul l'événement de plus haute priorité s'affiche quand plusieurs se chevauchent.
- [ ] La simulation de date ne change rien pour les visiteurs.
- [ ] Un bandeau fermé ne réapparaît pas pendant le même événement.

## Bloquée par

- Phase 2
- Phase 12

---

## Phase 25 : Décorations 3D et effets saisonniers

**User stories** : US-88, US-89

### Ce qu'on livre

Un événement peut ajouter à la scène 3D des décorations, placées sur des
emplacements prévus, et des effets comme la neige ou les confettis, avec une
intensité réglable. Il peut aussi mettre un contenu en avant. Le propriétaire
enrichit la bibliothèque de décorations avec ses propres objets 3D.

### Critères d'acceptation

- [ ] La 3D décorée respecte les budgets de la phase 4 (au plus 3 Mo, moins de 5 s en 4G, au moins 30 images par seconde).
- [ ] Un objet ajouté trop lourd ou invalide est refusé avec une explication.
- [ ] Les effets disparaissent avec la réduction des animations.

## Bloquée par

- Phase 24
- Phase 4

---

## Phase 26 : Tableau de bord complet et administration sur téléphone

**User stories** : US-93, US-94

### Ce qu'on livre

Le tableau de bord résume l'activité à traiter en priorité : invitations
consultées, commentaires à modérer, demandes de contact, messages clients. Les
actions courantes de l'administration se font confortablement sur téléphone.

### Critères d'acceptation

- [x] Chaque élément du tableau de bord mène directement à l'action à faire.
- [x] Modérer un commentaire, répondre à un message et régler les disponibilités se font sur un écran de téléphone sans défilement horizontal.

## Bloquée par

- Phase 8
- Phase 16
- Phase 21

---

## Phase 27 : Atelier complet

À livrer avant les phases 24 et 25 : elle sert au quotidien.

**User stories** : US-95, US-96, US-97

### Ce qu'on livre

**Les recruteurs.** Une liste des recruteurs invités, avec recherche, filtres et
tri, puis une fiche par personne : son entreprise, les invitations reçues et leur
échéance, ses visites et ce qu'elle a lu.

**Les technologies.** Le propriétaire crée, modifie et retire une fiche de
technologie dans les deux langues. L'import ne remplace pas ce qui a été modifié
dans l'atelier.

**Les études de cas.** Le propriétaire crée une étude de cas de zéro : ses
repères (rôle, période, équipe, chiffres clés, technologies), son texte et ses
dessins. Elle naît privée, et il choisit ensuite qui la voit.

**Le tableau de bord.** « Pages les plus lues » donne le nom des pages dans la
langue du propriétaire, pas un morceau de leur adresse.

### Critères d'acceptation

- [ ] Plus aucune section de l'atelier n'est marquée « bientôt ».
- [ ] La fiche d'un recruteur réunit ses invitations, ses visites et ses lectures, et mène à chaque présentation envoyée.
- [ ] Une technologie utilisée par une étude de cas ou le CV ne se retire qu'après une confirmation qui le dit.
- [ ] Une étude de cas créée dans l'atelier se publie sans passer par l'import, et reste invisible des visiteurs tant qu'elle est privée.
- [ ] Chaque page du site a son nom dans « Pages les plus lues », dans les deux langues (test).

## Bloquée par

- Phase 5
- Phase 7
- Phase 14
