# Architecture

Ce dépôt contient le site personnel de SOCGNA Childéric, écrit entièrement en
Rust. Ce n'est pas un simple portfolio : c'est une plateforme qui présente un
profil, des projets, des articles et des ateliers techniques, administrée depuis
un tableau de bord, et que des recruteurs peuvent explorer avec un compte dédié.

## Vision produit

| Domaine | Ce que le site permet |
|---|---|
| Vitrine 3D | Page d'accueil qui raconte « le voyage d'une requête » au défilement, guidée par un personnage 3D à l'image du propriétaire. |
| Profil et CV | Plusieurs présentations des mêmes expériences, selon la candidature visée. |
| Projets | Les projets en cours et passés, gérés depuis l'administration. |
| Blog | Articles et commentaires. |
| Ateliers | Concepts de programmation présentés avec diagrammes, code et exercices. |
| Comptes | Le propriétaire administre tout ; un recruteur reçoit un compte pour explorer le travail ; les visiteurs commentent. |
| Administration | Tableau de bord pour gérer tout ce qui précède. |

## Découpage en bounded contexts

Chaque domaine métier est un *bounded context* isolé, découpé en couches dont
les dépendances ne vont que vers l'intérieur :

```
presentation (apps/)  ─►  application  ─►  domain  ◄─  infrastructure
```

- **domain** : règles métier pures. Aucune entrée-sortie, aucun framework.
  Les *value objects* sont validés à leur construction : une entité ne peut pas
  contenir de donnée invalide. Les ports (traits de repository) y sont déclarés.
- **application** : cas d'usage (commandes qui modifient, requêtes qui lisent),
  qui orchestrent le domaine à travers ses ports et renvoient des DTO.
- **infrastructure** : adaptateurs qui implémentent les ports (PostgreSQL).
- **presentation** : les applications de `apps/`, qui assemblent le tout.

Le compilateur fait respecter ces règles : chaque couche est un crate, et un
crate du domaine ne peut pas dépendre de `sqlx` ou de Leptos.

| Contexte | État | Responsabilité |
|---|---|---|
| `identity` | en place | Comptes, profil du propriétaire, droits ; accès : mots de passe, codes reçus, passkeys, codes de secours, liens de connexion, sessions. |
| `site` | en place | Contenus éditoriaux du site : les citations et le parcours d'une requête qu'elles accompagnent, le carnet de lecture (livres et passage retenu de chacun) et les publications des réseaux mises en avant sur l'accueil. |
| `resume` | en place | Disponibilités du propriétaire (nouveau poste, mission), profil professionnel et catalogue du parcours : expériences, formations, compétences et certifications, racontées sous plusieurs angles ; à venir : présentations composées par candidature dans l'administration. |
| `geography` | en place | Pays (keshvar : noms en français et en anglais, drapeaux, indicatifs) et villes de GeoNames, cherchés par le début de leur nom. |
| `portfolio` | en place | Études de cas des projets (faits, chiffres, récit structuré, schémas SVG) et technologies qui les relient. |
| `audience` | en place | Fréquentation du site public comptée sans suivre personne : un total par jour, heure (UTC), page sans sa langue et famille de provenance ; ni cookie, ni adresse IP, ni ligne par visiteur. Le navigateur range ces heures dans son propre fuseau. |
| `blog` | en place | Ateliers de programmation compris. Articles racontés dans chaque langue : un brouillon et le texte publié par langue, une adresse traduite, des thèmes gérés, une mise à la une sur l'accueil. |
| `discussion` | en place | Les commentaires des membres sous les articles et les ateliers, quelle que soit la langue lue : le premier attend une validation, les suivants sont publiés aussitôt ; un niveau de réponse, 15 minutes pour corriger, 10 par heure. Signalements, décisions du propriétaire, membres bloqués. Ce qui est commenté est nommé par son type et son identifiant, sans clé étrangère vers un autre contexte. |
| `client` | en place | Demandes des prospects (page de contact), organisations clientes et leurs interlocuteurs, projets suivis phase par phase, tâches du propriétaire, messages, documents versionnés et e-mails groupés ; à venir : factures. |

## Arborescence

```
Cargo.toml                    workspace, dépendances et lints partagés
migrations/                   migrations SQL, appliquées par `sk-cli migrate`
packages/
  shared/kernel/              conventions communes : CommandHandler, QueryHandler, RepositoryError, Language, Actor, Grant
  shared/document/            texte riche : Document de blocs typé et versionné, partagé par le serveur et l'éditeur (compilé aussi pour le navigateur) ; lecture du Markdown des imports
  bc/identity/
    domain/                   Account, Profile, value objects ; access/ : Identifier, Password, OneTimeCode, Passkey, ProviderLink, RecoveryCode, LoginLink, Session ; ports AccountRepository, AccessRepository
    application/              RegisterMember, RegisterOwner, GetOwnerProfile ; enrôlement, connexion (mot de passe, code reçu, passkey), codes de secours ; ports PasskeyCeremony, OneTimeCodeSender, IdentityProvider
    infrastructure/           PgAccountRepository, PgAccessRepository, WebauthnCeremony (webauthn-rs), Casdoor (reqwest) derrière Guarded
  bc/resume/
    domain/                   Availability, AvailabilityKind, AvailabilityStatus, port AvailabilityRepository
    application/              GetAvailabilities, StateAvailability
    infrastructure/           PgAvailabilityRepository
  bc/geography/
    domain/                   Country, CountryCode, City, CityId, clé de recherche sans accents ; ports CountryCatalog, CityRepository
    application/              SearchCountries, SearchCities, ResolvePlace, ImportCities
    infrastructure/           KeshvarCountries, lecture des fichiers GeoNames, PgCityRepository
  bc/site/
    domain/                   Quote, QuoteTranslation, JourneyStep, port QuoteRepository
    application/              ImportQuotes, GetJourneyQuotes
    infrastructure/           PgQuoteRepository
  bc/blog/
    domain/                   Article, Version, Draft, Publication, Topic ; ports ArticleRepository, TopicRepository
    application/              ListArticles, GetArticle, FeaturedArticles, ImportArticles
    infrastructure/           PgBlogRepository
apps/
  web/                        site Leptos (rendu serveur + hydratation WebAssembly)
    src/app/                  document HTML, routeur, table des routes, cadre des pages, pages
    src/features/<contexte>/  présentation d'un contexte : view models, server functions, composants
    src/shared/i18n/          langues : ce que le site dit de chacune, dates ; textes dans locales/ (leptos_i18n)
    src/shared/components/    éléments réutilisables, en atomic design : atoms/ (logo, icônes, tuile de calendrier), molecules/ (combobox, menu de recherche, sélecteur de date) ; un composant par fichier
    src/shared/browser.rs     accès au navigateur (minuteries, défilement, SVG), inertes côté serveur
    src/server/               côté serveur : AppState, réglages, routeur Axum, cookies de session, lien de connexion, robots et plan du site, cache
    style/                    Tailwind CSS 4 : jetons du design, un fichier par composant et par page
    brand/                    sources des images de partage et de l'icône, et leur script de rendu
    character/                personnage 3D : script Blender, scène three.js, images fixes, construction
    public/                   polices, images et fichiers statiques ; `character/` est produit par la construction
  cli/                        sk-cli : migrations, seed, import des citations et des villes, lien de passkey ; geonames/fetch.sh télécharge les villes
content-example/              exemple du fichier de citations ; le vrai, `content/`, reste hors du dépôt
sk-deploy/                    production : Compose, Caddy, scripts, sauvegardes
.github/workflows/            intégration et livraison continues
docs/
```

## Décisions

- **Leptos 0.8 + Axum.** Rendu côté serveur pour un affichage immédiat et un bon
  référencement, puis hydratation pour l'interactivité. Le même crate est
  compilé deux fois : `ssr` pour le serveur, `hydrate` pour le navigateur.
- **Server functions comme seule frontière.** Le navigateur n'appelle que des
  server functions, qui délèguent aux cas d'usage. Les composants ne voient que
  des view models sérialisables, jamais des objets du domaine. Un échec
  revient typé (`AppError` : interdit, introuvable, refusé, e-mail non parti,
  panne, serveur injoignable) avec son statut HTTP ; la page le reconnaît par
  sa variante et le dit dans la langue du lecteur, le détail reste dans le
  journal du serveur.
- **Injection par le contexte Leptos.** `AppState` est construit une fois au
  démarrage et fourni à chaque requête ; les handlers sont génériques sur leur
  repository, ce qui permet de les tester avec des doublures en mémoire.
- **Requêtes SQL statiques vérifiées par les tests.** `sqlx` 0.9 interdit les
  requêtes construites dynamiquement. Les requêtes ne sont pas vérifiées à la
  compilation, pour que le projet compile sans base de données ; des tests
  d'intégration les exécutent sur un vrai PostgreSQL.
- **Migrations embarquées.** `sk-cli migrate` les applique ; aucun outil externe.
- **3D : three.js piloté par Leptos.** Le personnage de l'accueil, debout à côté
  de l'écran du circuit, est rendu par three.js, chargé sur l'accueil seulement,
  derrière une frontière `wasm-bindgen` réduite : monter la scène, jouer une
  animation, regarder un point, passer en vue d'architecte, tout libérer. Elle
  suit le thème d'elle-même. Le texte, rendu par le serveur, ne l'attend jamais :
  une image fixe (une par thème, une pour la vue d'architecte) s'affiche d'abord,
  et la 3D la recouvre une fois dessinée. Un court script, juste après le canvas,
  lance la scène pendant la lecture de la page, sans attendre l'hydratation ;
  Leptos l'adopte ensuite, ou la lance lui-même après une navigation. Ni l'un ni
  l'autre ne la lance si le visiteur a demandé moins d'animations, économise ses
  données, a une connexion lente ou pas de WebGL 2 : l'image reste seule. Quitter
  l'accueil libère tout, contexte WebGL compris. three.js plutôt que three-d (en
  Rust), qui ne gère ni le skinning, ni les fondus entre animations, ni la
  compression meshopt. Le code JavaScript est assemblé et minifié par esbuild,
  un exécutable autonome : pas de Node.
- **Personnage produit par script.** Un script Blender versionné construit le
  personnage (une seule maille déformée par un squelette de neuf os, les
  animations repos, salut et frappe au clavier, une forme pour la main qui sort
  de la poche), puis gltfpack le quantifie et le compresse (meshopt). Le rendu
  utilise des matcaps : le téléphone n'a aucune lumière à calculer.
  `apps/web/character/build.sh` refait tout avec des outils figés et vérifiés
  (`fetch.sh`) : le modèle, les matcaps, le code, les images fixes (rendues par
  Chrome sans écran), publiés sous des noms hachés dans `public/character/`,
  servis avec un cache d'un an ; un fichier Rust généré donne leurs adresses à la
  page. Mesuré sur l'accueil : 484 Kio transférés pour le personnage, texte
  affiché en 1,3 s et 3D en 4,1 s en 4G sur un téléphone simulé (processeur
  ralenti quatre fois).
- **Deux langues, une adresse par langue.** Chaque page existe en français et en
  anglais, sous `/fr/…` et `/en/…` ; seul ce préfixe change, les segments
  sont en anglais dans les deux langues (`/fr/client-space`, `/en/client-space`), comme
  les ancres de l'accueil (`#method`). Les deux langues ont la même place : pas
  de langue sans préfixe, donc une seule adresse par page et par langue. Le
  routeur déclare chaque page une seule fois sous un paramètre `:lang`
  (`ParentRoute` de leptos_router) ; la vue de ce paramètre en fait la langue
  de l'unique contexte leptos_i18n (`I18nContextProvider`), qui retient la
  langue dans son cookie, lit `Accept-Language` et pose `<html lang>`.
  `leptos_i18n_router` (`I18nRoute`) n'est pas utilisé : il impose une langue
  par défaut sans préfixe et appelle la navigation du routeur côté serveur.
  Une table de routes typée donne l'adresse de chaque page dans chaque langue :
  aucun composant n'écrit de chemin à la main, et un test vérifie que le
  routeur sert toutes les adresses de la table. Axum sert ces routes une fois
  par langue. `/` envoie le visiteur dans la langue retenue par le cookie,
  sinon dans celle de son navigateur. Les textes de
  l'interface sont rangés dans les espaces de noms de leptos_i18n, un fichier
  par langue et par espace (`apps/web/locales/<langue>/<espace>.json` : la clé
  `resume.title` vit dans `fr/resume.json`) ; `build.rs` déclare chaque fichier
  de la langue par défaut comme un espace et leptos_i18n les compile en un module typé :
  une clé inconnue ne compile pas, et `t!`/`td_string!` lisent la langue du contexte.
  Des tests vérifient que les deux langues ont les mêmes espaces, avec les mêmes clés et
  variables, et la typographie française.
- **Thème sans flash.** Un script de quelques octets, en tête du document, pose
  le thème choisi ou celui du système avant le premier affichage. La vague
  d'encre du changement de thème (View Transitions) vit dans un petit module
  JavaScript appelé depuis Rust par `wasm-bindgen`.
- **L'accueil, voyage d'une requête.** Une bille parcourt un circuit dessiné
  (interface, API, domaine, données, retour, réponse) au fil du défilement ; chaque
  étape présente une facette du travail. La géométrie (échantillonnage du rail,
  arrêts de chaque chapitre, progression de lecture) est faite de fonctions pures
  en Rust, testées ; le navigateur ne fournit que les mesures. Le dessin est rendu
  par le serveur : sans JavaScript, la page reste lisible de bout en bout. Le
  prologue (des post-it d'event storming qui se rangent dans le circuit) est une
  animation CSS, jouée une fois par session et jamais en mouvement réduit.
- **Citations en base.** Chaque étape porte une citation avec son auteur, son
  œuvre et sa date ; une traduction dit qu'elle en est une (le domaine refuse une
  traduction sans mention, et une mention sur le texte original). Elles viennent
  d'un fichier YAML importé par `sk-cli import-quotes`, qui valide tout avant
  d'écrire : un import invalide ne change rien.
- **Études de cas à deux niveaux.** Une étude de cas se lit d'abord en trente
  secondes (rôle, période, équipe, un à quatre chiffres clés, trois à cinq
  technologies principales, un dessin), sur le premier écran, puis en détail
  (contexte, rôle, architecture, décisions et alternatives, résultats). Le récit
  est écrit en Markdown dans `content/portfolio/` et converti à l'import en un
  document structuré et versionné (titres, paragraphes, listes, code, citations,
  figures ; crate partagée `sk_document`), stocké en JSONB : la page n'interprète jamais de Markdown ni de HTML
  venu du contenu. Les schémas sont des SVG dessinés au style du site, vérifiés
  à l'import (ni script, ni attribut d'événement, ni lien sortant) et coloriés
  par le thème via quelques classes. Le code est colorié côté serveur par
  syntect, en classes que le thème colore. La liste se filtre par technologie et
  par type de projet (personnel, client, employeur) dans l'adresse
  (`?technology=…&kind=…`) ; chaque technologie a sa page. Un projet client ou
  employeur n'est publié qu'avec son accord.
- **Articles : un brouillon et un texte publié par langue.** Un article se
  raconte en français, en anglais ou dans les deux ; chaque version a son
  adresse (`/fr/articles/…`, `/en/articles/…`, le slug traduit), son brouillon
  et le texte que lisent les visiteurs. Publier copie le brouillon ; les
  modifications suivantes restent un brouillon jusqu'à la publication suivante,
  la date de première publication est gardée. Seul le propriétaire voit les
  brouillons. Un lecteur dont la langue manque voit l'article dans l'autre,
  signalé, et son adresse dans sa langue mène à une page qui le dit. Les thèmes
  sont une liste gérée (un slug, un nom par langue). Le corps est un document
  `sk_document`, rendu par le même composant que les études de cas, dans la
  même feuille `.prose` que l'éditeur.
- **Éditeur par blocs écrit en Leptos.** Le texte s'écrit en place, chaque
  bloc dessiné avec les éléments de la page publiée : ce que voit le
  propriétaire est ce que liront les visiteurs. Les habitudes de Markdown
  (`#`, `-`, `1.`, `>`, ```` ``` ````) changent un bloc, `/` ouvre le menu des
  blocs, tout se fait au clavier. Le modèle de l'éditeur (un bloc par élément
  de liste) est pur et testé : un document importé revient identique, donc
  une étude de cas s'ouvre et se modifie sans perte. Il enregistre seul ;
  publier copie le brouillon pour les lecteurs.
- **Images dans un stockage objet (RustFS).** Une image choisie dans
  l'éditeur part aussitôt au serveur (`/media/{type}`, propriétaire
  seul), qui la redresse selon l'appareil photo, la ramène à 1600 pixels de
  large au plus et l'encode à nouveau (`packages/shared/media`, crate
  `sk_media`) : JPEG pour une photo, PNG pour une capture ou ce qui a de la
  transparence, le plus léger des deux. Rien du fichier d'origine ne survit
  que ses pixels et son nom : ni lieu, ni date, ni appareil. Elle est rangée
  sous ce nom en slug, suivi du début de l'empreinte de son contenu
  (`architecture-hexagonale-51c9aa3bb77d.jpg`), dans un bucket S3 (RustFS, comme GIPES et Maduka),
  dans le dossier de son type de contenu (`media/content/articles`,
  `media/content/projects` ; un nouveau type est une variante de
  `ContentKind`), pour s'y retrouver dans la console de RustFS,
  et le document ne garde que ce nom, sa taille et ses mots (description pour
  qui ne la voit pas, légende). `/media/{type}/{nom}` la sert à tous, en cache
  immuable : un nom ne désigne jamais d'autres octets, et
  celui d'une image de brouillon ne se devine pas. Les requêtes S3 sont
  signées par `rusty-s3` et envoyées par `reqwest`, sans SDK.
- **Le texte d'une étude de cas se reprend dans l'éditeur.** Une étude de cas
  importée s'ouvre dans le même éditeur par blocs que les articles
  (`/admin/case-studies/{slug}`), une langue à la fois, toutes ses sections
  comprises. Seul son texte s'y modifie : chiffres, technologies, schémas et
  visibilité restent ceux de l'import, et un schéma ne peut apparaître que
  s'il a été importé. Ce texte est en ligne dès qu'il est enregistré, donc il
  s'enregistre à la demande (bouton ou Ctrl/⌘ S), jamais tout seul, à
  l'inverse d'un brouillon d'article. Un nouvel import le remplace : les
  fichiers restent la source tant que l'atelier ne gère pas le reste.
- **Une formule ou une figure garde sa source.** L'éditeur écrit une formule en
  LaTeX et une figure en Typst ; le serveur en tire du MathML et un SVG dont le
  noir suit la couleur du texte, montrés pendant l'édition tels que les lecteurs
  les recevront. Rien n'est exécuté dans le navigateur, et le document ne garde
  que la source. Une source qui ne se dessine pas, ou une figure de plus de
  200 Ko, est signalée sous le bloc, et la publication est refusée par le cas
  d'usage lui-même (port `FigureCheck`) ; une étude de cas ou une page en ligne
  refuse de même l'enregistrement. Encadrés, chiffre clé, décision, avant/après,
  chronologie et carte de technologie s'écrivent à leur place, dans le dessin
  de la page publiée.
- **Un atelier est une forme d'article.** Il partage avec lui l'éditeur, les
  thèmes, les traductions, la publication et la corbeille ; seules changent sa
  liste (`/fr/workshops`) et ses adresses. Un contexte à part aurait recopié tout
  `blog` : la forme (`blog_domain::Form`), choisie à la création, suffit.
- **Thèmes gérés, adresses stables.** Les thèmes des articles se nomment dans
  chaque langue depuis l'atelier ; leur adresse vient du nom anglais et ne
  change plus, pour que les liens filtrés déjà partagés tiennent. Supprimer un
  thème laisse aux articles leurs autres thèmes.
- **Ce que chacun voit, filtré au serveur.** Une étude de cas est publique,
  restreinte (les recruteurs connectés et le propriétaire) ou privée (le
  propriétaire seul : un brouillon) ; un titre de niveau 2 marqué
  `{.restricted}` ou `{.private}` dans le Markdown retire de même toute sa
  section. La règle (`sk_kernel::Visibility::admits`) s'applique dans les cas
  d'usage : ce qui n'est pas destiné au lecteur ne quitte jamais le serveur,
  ni dans une liste, ni dans le plan du site (qui ne contient que le public),
  ni dans un aperçu de partage, ni dans une réponse de server function, et
  une adresse vers un contenu inaccessible répond la même 404 qu'un contenu
  inexistant. Le numéro de téléphone du propriétaire ne va qu'aux recruteurs
  connectés (CV, présentation, PDF) ; l'adresse e-mail et LinkedIn restent
  publics, avec son accord.
- **Carnet de lecture et publications.** Un livre du carnet garde un passage :
  une citation de la bibliothèque (`sk-cli import-reading`, après les
  citations). Le pied de chaque page en tire une au hasard, côté serveur, à
  chaque visite, et renvoie à son livre (`/fr/reading#book-…`) ; le cas
  d'usage reçoit le tirage en paramètre et reste déterministe. Les
  publications mises en avant sur l'accueil (`sk-cli import-posts`) sont de
  simples liens sortants en https avec un court texte par langue : jamais de
  widget ni de script d'un réseau, donc aucun pistage ; la section disparaît
  tant qu'il n'y en a pas. La page Méthode (`/fr/method`) suit la démarche du
  propriétaire, de la vision à la supervision.
- **Les pages du site s'éditent sans perdre leur structure.** Le texte de
  l'accueil et de la Méthode a une version d'origine dans les traductions ;
  l'atelier (`/admin/pages`) en réécrit les lignes, langue par langue, et une
  ligne vidée reprend l'original. Les étapes, leur ordre et le circuit restent
  dans le code. À propos et Services sont des documents écrits dans l'éditeur
  par blocs : absents du site (404, ni pied de page ni plan du site) tant
  qu'ils ne sont pas publiés dans les deux langues. Citations, carnet de
  lecture, publications et CV se gèrent aussi dans l'atelier ; une fiche exige
  ses deux langues, sa suppression est définitive et se confirme en tapant son
  nom, et elle est refusée tant qu'autre chose l'utilise. Un import ne
  remplace pas ce qui a été modifié dans l'atelier, sauf avec
  `--replace-edited`.
- **Un client n'est vu que de son organisation.** Un prospect écrit sur
  `/fr/contact` ; le propriétaire en est prévenu par e-mail et répond dans
  l'atelier (`/admin/requests`). Accepter ouvre une organisation et invite ses
  interlocuteurs, chacun avec son compte et le droit `Client` ; décliner
  prévient le prospect, sauf message indésirable. Les membres sont égaux : tous
  voient l'espace (`/fr/client-space`) et peuvent y inviter un collègue. Une
  seule règle décide de l'accès, dans le contexte `client`, et l'organisation
  d'un autre répond comme si elle n'existait pas. Un client n'a jamais de mot
  de passe : lien reçu par e-mail ou passkey. Son droit n'ouvre ni les contenus
  restreints, réservés aux recruteurs, ni l'atelier. Le formulaire est protégé
  par un champ piège, trois demandes par jour et par adresse e-mail et cinq
  messages par heure et par adresse IP (comptés en mémoire). Une demande non
  acceptée est effacée au bout d'un an.
- **Un projet client est son historique.** Chaque décision (phase commencée,
  livrables remis, changements demandés, phase validée, arrêt, reprise, état
  des lieux) ajoute une ligne datée qu'on ne modifie plus ; la phase en cours
  et la frise se lisent dans ces lignes. Le propriétaire mène le projet, mais il ne
  clôt rien seul : une phase se termine quand un membre de
  l'organisation valide les livrables qu'il a sous les yeux (une validation
  faite sur une page dépassée est refusée). Après un arrêt, la reprise passe
  par un état des lieux, que le client lit.
- **Un fil de messages par projet, et des e-mails déduits des faits.** Le client
  et le propriétaire s'écrivent dans `client_messages` ; un message envoyé ne se
  modifie plus. Rien n'est mis en file d'attente : toutes les minutes, `SendNews`
  relit ce qui s'est passé depuis la dernière annonce faite à chacun
  (`client_project_followers`) et n'annonce ni ce qu'il a fait lui-même, ni ce
  qu'il a déjà lu, ni ce qu'il a refusé (`client_news_refused`). L'e-mail part
  après cinq minutes de calme, trente au plus : des messages rapprochés n'en font
  qu'un. Il est marqué après l'envoi : un échec est retenté, une panne ne perd
  rien ; au bout d'un jour, une nouvelle n'en est plus une.
- **Des documents par versions, jamais remplacés.** Un `Document` d'un projet est
  la suite de ses versions (`client_documents`, `client_document_versions`) :
  déposer un fichier du même nom, ou choisir « Nouvelle version », en ajoute une.
  Le format se lit dans les premiers octets du fichier, pas seulement dans son
  nom ; 25 Mo au plus. Les fichiers sont dans le stockage objet, sous
  `clients/{projet}/{document}/`, qu'aucune adresse publique ne sert : le site
  les remet lui-même (`/client-files/…`), en téléchargement seulement, après la
  même règle d'accès que le projet (`project_for`). L'adresse d'un document
  d'une autre organisation répond comme une adresse qui n'existe pas. Un dépôt
  entre dans l'historique et dans les e-mails groupés. La sauvegarde de
  `sk-deploy` les copie avec les images dès qu'un second serveur S3 lui est
  donné (`BACKUP_S3_*`) ; sinon, seule la base est sauvegardée.
- **Rien d'un client ne se publie sans son accord, daté.** Sur la page du
  projet, un membre donne son avis ; l'accord de publication est une case à
  part, jamais cochée d'avance, qui porte sur ces mots précis et dit si le nom
  de l'organisation peut apparaître. Le domaine refuse de publier sans accord
  (et la base aussi, par une contrainte) ; d'autres mots demandent un nouvel
  accord et une nouvelle publication ; l'accord retiré, le témoignage quitte
  le site aussitôt. Un témoignage publié se lit à `/{langue}/testimonials/{id}`
  et se commente comme un article ; tant qu'il n'y en a aucun, ni la page, ni
  le lien, ni la section de l'accueil n'existent.
- **Une étude de cas tirée d'un projet suit l'accord du client.** Le
  propriétaire demande, un membre accepte avec la liste des mots à garder
  privés, ou refuse, et peut changer d'avis. L'étude de cas garde le lien vers
  le projet, et les lecteurs la reçoivent par un dépôt intermédiaire (`Agreed`,
  port `ClientAgreements`) : sans accord, elle redevient un brouillon pour
  tous ; avec accord, `Mask` remplace chaque mot privé par « ••• » dans les
  titres, le texte, les chiffres et les schémas, pour tout le monde. Seul
  l'éditeur du propriétaire lit l'original. L'adresse ne se masque pas : une
  adresse qui contient un mot privé est refusée. Une présentation déjà envoyée
  à un recruteur reste, elle, telle qu'elle a été figée.
- **Les tâches d'un projet restent au propriétaire.** Chaque projet a son
  tableau (à faire, en cours, à vérifier, terminé), que le client ne voit
  jamais. Une tâche se déplace à la souris, au doigt par sa poignée, aux
  flèches du clavier, ou depuis sa fiche. Un déplacement s'affiche aussitôt et
  part ensuite, dans l'ordre ; le tableau porte un numéro de révision, si bien
  que deux fenêtres ouvertes ne s'écrasent pas.
- **Le tableau de bord commence par ceux qui attendent.** Sa liste « À faire »
  réunit ce que plusieurs contextes savent : les demandes de contact sans
  réponse (la plus ancienne d'abord), les messages de clients non lus, les
  commentaires signalés puis en attente, et ensuite les candidatures. Chaque
  ligne mène à l'endroit où l'on agit : le fil du projet, la liste des
  commentaires déjà filtrée. `board::draw` reste une fonction pure, testée sans
  base. Modérer, répondre et déclarer ses disponibilités se font sur un
  téléphone, sans défilement horizontal.
- **Un catalogue, plusieurs angles.** Chaque expérience, formation, compétence
  ou certification est saisie une fois, dans chaque langue du site, et peut se
  raconter sous plusieurs angles (`leadership`, `management`…) : un angle
  remplace le résumé et les réalisations de l'entrée, les faits (organisation,
  période, technologies) restent les mêmes. Le CV public (`/fr/resume`) se lit
  en version générale ou sous un angle (`?angle=…`) ; les présentations par
  candidature choisiront leurs entrées et leur angle. Le catalogue vient d'un
  fichier YAML importé par `sk-cli import-resume`, qui valide tout avant
  d'écrire ; sa saisie dans l'administration viendra avec elle. Les
  compétences et les entrées nomment les technologies par le slug du
  portfolio, sans clé étrangère entre les deux contextes : le web relie une
  compétence aux projets de sa technologie quand il y en a, et la page d'une
  technologie à sa compétence dans le CV. Le titre affiché sous le nom vient
  du profil du CV, dans la langue de la page. Le CV s'imprime ou s'enregistre
  en PDF sur A4 tel qu'il est : la feuille seule, en noir sur blanc, sans
  entrée coupée entre deux pages. Le numéro de téléphone n'y figure que pour
  un recruteur connecté.
- **Une présentation en PDF.** Le recruteur, ou le propriétaire, télécharge
  la présentation figée en PDF (`/presentation/{id}/pdf`), selon la même règle
  que sa lecture. Typst la compose côté serveur (`packages/shared/pdf`) à
  partir d'un modèle (`apps/web/pdf/presentation.typ`) et des polices du site
  converties en TTF statiques (`apps/web/pdf/fonts.sh`) ; le contenu lui
  arrive en JSON, jamais comme du balisage, et le modèle ne peut lire aucun
  autre fichier. Chaque téléchargement d'un recruteur est noté et paraît dans
  l'historique de son invitation.
- **Un article ou un atelier en PDF.** `/{langue}/articles/{slug}/pdf` compose
  la page telle que le lecteur a le droit de la lire : les sections
  restreintes ou privées en sont absentes pour les autres. Les formules
  LaTeX y sont composées par les mathématiques de Typst, à partir du même
  analyseur que la page, et les figures reprennent le même dessin. Un PDF
  déjà composé est gardé en mémoire tant que son contenu ne change pas.
- **Comptes et droits.** Les utilisateurs sont des comptes ; le propriétaire est
  le compte qui détient le droit `owner` (un seul, garanti par un index unique).
  Les droits sont vérifiés dans les cas d'usage : chacun reçoit un `Actor`
  (visiteur ou compte avec ses droits) et refuse ce qui ne lui revient pas. Les
  server functions ne font que lire la session et transmettre l'acteur.
- **Connexion par identifiant, puis mot de passe, code reçu ou passkey.** Tout
  compte se connecte avec son email ou son numéro de téléphone (comparé sur ses
  seuls chiffres), puis au choix : un mot de passe (12 à 128 caractères, haché
  en Argon2id), un code à six chiffres reçu (valable 10 minutes, 5 essais, un
  nouveau au plus chaque minute, seul le dernier compte) ou une passkey. Les
  erreurs ne disent pas si le compte existe : un identifiant inconnu échoue
  comme un mauvais mot de passe, après une vérification Argon2 factice, et la
  demande de code répond pareil sans rien envoyer. L'envoi passe par le port
  `OneTimeCodeSender` : SMTP (`SMTP_URL`, `MAIL_FROM`) pour l'email ; le SMS
  attend un fournisseur. En développement, `LOG_SIGN_IN_CODES=true` écrit les
  codes dans le journal (refusé si `SITE_URL` est en HTTPS). L'administration
  reste réservée au propriétaire. `sk-cli passkey-link`
  émet un lien à usage unique valable 15 minutes (`/auth/passkey/…`, sans langue :
  il redirige vers la langue du compte). L'ouvrir ne le consomme pas, un
  scanner de courriel peut le suivre sans dommage : le secret passe dans un
  cookie et sort de l'adresse, et c'est l'enregistrement de la passkey qui le
  consomme. Dix codes de secours, imprimés une fois et stockés hachés,
  remplacent une passkey perdue ; chacun ne sert qu'une fois. La session est en
  base, son cookie `HttpOnly`, `SameSite=Lax`, `Secure` en HTTPS, valable 14
  jours. Les échanges WebAuthn en cours restent en mémoire, cinq minutes au
  plus : le site tourne en une seule instance.
- **Qui insiste attend.** Les connexions par mot de passe, par code et par
  code de secours comptent les échecs par identifiant saisi (qu'un compte
  l'ait ou non) et par adresse IP, en base et hachés. Après 5 échecs pour un
  identifiant, 20 pour une adresse (bureau, réseau mobile partagés), l'essai
  suivant attend 30 s, puis 1 min, 5 min, 15 min, 1 h ; le mot de passe n'est
  même pas vérifié pendant l'attente. Une connexion réussie efface les échecs
  de l'identifiant, pas ceux de l'adresse ; un compte oublie ses échecs après
  24 h. Derrière Caddy (`BEHIND_PROXY=true`), l'adresse est la dernière
  ajoutée à `X-Forwarded-For`, les précédentes pouvant être forgées.
- **Membres : l'adresse est prouvée avant que le compte existe.** Sur
  `/{lang}/join`, un visiteur donne son adresse ou passe par un compte tenu
  ailleurs (Google, GitHub) ; l'inscription en cours (`sign_ups`, une
  demi-heure) ne devient un compte qu'une fois l'adresse prouvée et le nom
  donné. Une adresse connue reçoit un lien de connexion, sans que la page le
  dise : une adresse, un compte, quel que soit le chemin.
- **Google et GitHub passent par Casdoor.** Lui seul les connaît et garde leurs
  clés ; le site lit dans l'application ce qu'elle propose
  (`SocialProviders::offered`, gardé cinq minutes) et envoie le navigateur à
  Casdoor avec `provider_hint`, qui le conduit droit au bon fournisseur. Le
  retour se fait sur `/auth/callback` (code d'autorisation avec PKCE, preuve
  gardée dans le cookie `sk_proof`, jeton jamais conservé). Une adresse que
  Casdoor ne dit pas vérifiée (`email_verified`) n'ouvre et ne lie rien : le
  site y envoie son propre lien. Ce chemin n'ouvre jamais le compte du
  propriétaire. Casdoor absent, les boutons disparaissent et le lien par e-mail
  reste.
- **Chaque contexte rend et efface ce qu'il sait d'une personne.** Le port
  `sk_kernel::PersonalRecords` (rassembler, renommer, effacer) a une
  implémentation par contexte qui garde quelque chose sur quelqu'un ; `AppState`
  les compose. L'export (`/auth/my-data`) les réunit dans un fichier JSON. La
  suppression efface tout, le compte en dernier ; ce qui appartient à un projet
  client (messages, décisions, documents) reste, signé « Compte supprimé ». Le
  compte du propriétaire ne se supprime pas : refusé dans le cas d'usage et par
  la requête. Un contexte qui se met à garder des données sur quelqu'un ajoute
  sa part.
- **Casdoor d'abord, le site en relais.** Un fournisseur d'identité (Casdoor
  aujourd'hui, `IDP_TYPE=casdoor`) vérifie d'abord les mots de passe et les
  codes, appelé par le serveur à travers son API comme le ferait sa propre page
  (code d'autorisation avec PKCE, puis `userinfo`) : les pages restent celles du
  site. Le compte du site est lié à l'utilisateur Casdoor (`provider_links`) et
  garde ses sessions, ses passkeys et ses codes de secours. Le site conserve une
  copie hachée du dernier mot de passe accepté et envoie ses propres codes :
  quand Casdoor ne répond pas (réseau, panne, instance arrêtée, réglage refusé),
  il prend le relais, et ne redemande Casdoor qu'après 30 secondes de pause.
  Casdoor a le dernier mot sur les comptes qu'il connaît : un mot de passe qu'il
  refuse est refusé, et le mot de passe d'un compte lié ne change que chez lui.
  Le port `IdentityProvider` ne connaît que « qui s'est connecté » : remplacer
  Casdoor, c'est un autre adaptateur et un autre nom de fournisseur. Les
  passkeys restent au site, sur son propre domaine.
- **Un portail pour tous, un atelier caché.** Tout le monde se connecte au même
  endroit, `/fr/sign-in`, et a son compte sur `/fr/account` : rien dans ces
  adresses ni dans ces pages ne parle d'administration. C'est la session ouverte
  qui décide de la suite : le propriétaire arrive dans l'atelier
  (`/fr/admin/…`), les autres sur leur compte ou leur espace. Pour toute autre
  personne, connectée ou non, chaque adresse de l'atelier répond comme une
  adresse inconnue, `404` et la même page (`server/workshop_wall.rs`), sans
  renvoyer vers la connexion ; `robots.txt` et le plan du site n'en disent rien.
  Les e-mails du propriétaire passent par `/fr/sign-in?next=…`, qui ne mène qu'à
  une page de l'atelier. Cacher n'est pas protéger : le code du site est
  consultable, donc la vraie barrière reste la vérification du droit dans chaque
  cas d'usage. Une fois connecté, on n'atteint plus aucun formulaire de
  connexion avant de se déconnecter.
- **Installation par l'administration.** Tant que le site n'a pas de
  propriétaire, les pages publiques restent indisponibles et les pages de
  l'administration mènent à `/fr/setup` : le premier
  formulaire rempli crée le propriétaire, chez Casdoor aussi (`add-user`), le
  lie et ouvre sa session. Si Casdoor a déjà un utilisateur avec cet email, son
  mot de passe le prouve et les deux sont liés ; Casdoor n'est jamais écrasé.
  Casdoor absent, le compte vit sur le site seul. L'index unique du
  propriétaire ferme l'installation dès qu'elle a réussi. `sk-cli seed` reste
  l'autre voie, pour la production.
- **Une feuille d'installation en étapes, sans saisie libre.** La page
  d'installation occupe tout l'écran, sans en-tête du site, et ne défile pas :
  à gauche la feuille en quatre étapes horizontales (vous, vous joindre, où,
  accès), une seule à l'écran, chacune vérifiée avant d'ouvrir la suivante ;
  à droite le calque où la bille avance sur la séquence à chaque étape faite,
  et la nomenclature qui relit ce qui a été saisi. L'étape n'est pas dans
  l'adresse : un rechargement repart du début plutôt que d'une étape vide.
  Le pays et la ville sont choisis dans des listes cherchées sur le serveur
  pendant la frappe (avec un délai de 220 ms) ; le pays choisi apporte son
  indicatif, qu'un menu de recherche permet de changer. Le numéro est mis en
  forme et vérifié par le serveur (phonenumber). La date de naissance se
  choisit sur un calendrier qui commence par les années. Pendant l'envoi, la
  feuille est verrouillée et le bouton tourne ; un refus rouvre l'étape en
  cause, le curseur dans le champ. Le lieu est enregistré avec les noms dans
  la langue de la page.
- **Transition plutôt que suspense autour des pages.** Le garde du
  propriétaire et la page d'installation attendent leurs données dans une
  `Transition` : un `Suspense` suit aussi les ressources lues plus bas, et
  retirait puis remettait toute la page chaque fois qu'une recherche se
  relançait.
- **Disponibilités datées.** Le propriétaire règle depuis l'administration sa
  disponibilité pour un nouveau poste et pour une mission (disponible, à
  l'écoute, indisponible). L'accueil l'affiche avec sa date, et l'aperçu des
  liens partagés commence par elle : elle est lue avant l'envoi de la page.
- **Pages privées hors des moteurs.** Connexion, compte et administration sont
  en `noindex`, absentes du plan du site et refusées par `robots.txt`.
- **Icônes au trait.** Le logo et les icônes du site sont des composants SVG
  dessinés ; les icônes d'interface viennent de Lucide par `leptos_icons`
  (jeu `icondata_lu` seul), au même trait de 2px, rendues en SVG sans
  JavaScript.
- **Déploiement.** Une image Docker contient le serveur, le bundle et `sk-cli`.
  Sur le VPS, Docker Compose assemble Caddy (HTTPS automatique), le site,
  PostgreSQL, les migrations avant chaque démarrage et une sauvegarde
  quotidienne de la base. Les images et les sauvegardes vont dans un bucket
  d'une instance RustFS partagée, hors de cet assemblage ; un autre serveur S3
  peut recevoir les sauvegardes, avec une copie des images. Chaque push sur `main` passe les
  vérifications puis publie l'image, sous `latest` et sous son commit : un
  seul serveur, donc ni tag Git ni version. Une sauvegarde part avant chaque
  migration, qu'une ancienne image ne saurait défaire. Le pipeline compile sur la machine
  de GitHub, où son cache sert, et l'image ne fait que recevoir le résultat. Les fichiers du bundle portent
  l'empreinte de leur contenu et sont précompressés en brotli : le navigateur
  les garde un an.
- **Protections du navigateur.** Le serveur pose lui-même ses en-têtes
  (`server/protection.rs`), quel que soit le proxy : aucun autre site ne peut
  l'afficher dans un cadre, et une page n'exécute que les scripts du site. Ceux
  écrits dans la page sont reconnus à leur empreinte (`app::inline_scripts`) ou
  au jeton que Leptos donne à chaque réponse.
- **Arrêt propre.** À `SIGTERM`, que Docker envoie à chaque mise à jour, le
  serveur finit les requêtes reçues avant de partir (`server/shutdown.rs`).
- **Archive, corbeille et journal.** Rien ne disparaît d'un clic. Archiver
  (un article, une présentation) le retire du site et des listes courantes
  sans rien demander : la notification permet d'annuler. Mettre à la
  corbeille demande oui ou non ; la corbeille garde trente jours, puis le
  serveur supprime de lui-même (chaque heure). Supprimer pour de bon depuis la
  corbeille demande de recopier le titre ; vider la corbeille, de taper
  « vider ». Supprimer un thème demande son nom s'il classe des articles,
  oui ou non sinon ; retirer l'accès d'un recruteur demande oui ou non. Le
  journal (`/fr/admin/journal`) garde qui a fait quoi et quand : chaque
  commande de l'atelier passe par le décorateur `Recorded`, qui écrit une
  ligne après un succès seulement (un échec d'écriture est consigné dans les
  journaux du serveur sans faire échouer la commande), et des modifications
  répétées du même élément en trente minutes ne font qu'une ligne.
- **Un texte réécrit dans l'atelier survit à l'import.** Une étude de cas
  modifiée dans l'éditeur est marquée ; `sk-cli import-portfolio` garde ce
  texte et le signale, sauf avec `--replace-rewritten`.
- **Quitter sans enregistrer demande confirmation.** L'éditeur des études de
  cas, enregistré à la main, retient les liens du site (onglet de langue,
  fil d'Ariane, barre latérale) tant qu'un changement n'est pas enregistré,
  et le navigateur demande avant de fermer ou de recharger la page.
- **Qualité.** Clippy `pedantic` activé sur tout le workspace, `unsafe` interdit,
  `unwrap` interdit hors tests. Chaque exception est locale et justifiée par un
  `reason`.

## Tests

| Niveau | Où | Lancement |
|---|---|---|
| Domaine | modules `tests` des value objects et entités | `cargo test --workspace` |
| Cas d'usage | handlers, avec les repositories en mémoire de `testing.rs` | `cargo test --workspace` |
| Intégration | `packages/bc/*/infrastructure/tests`, sur PostgreSQL | `make test-db` |
| Présentation | langues, textes, table des routes, plan du site, cache, géométrie du parcours | `cargo test -p sk-web --features ssr` |
