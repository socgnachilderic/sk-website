# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

**Utilisateur principal : le recruteur technique**, partout dans le monde, en français ou en anglais. Il reçoit un lien ou une invitation et dispose de quelques minutes. Deux lecteurs se succèdent :

- **le chargé de recrutement**, non technique, qui trie en 30 secondes : qui est-ce, que fait-il, est-ce pertinent pour le poste ;
- **l'expert technique** (lead développeur, CTO, responsable SI), qui ouvre un ou deux projets pour juger les décisions, l'architecture et le code.

**Utilisateurs secondaires :**

- **le propriétaire**, qui prépare une présentation de CV par candidature, publie projets, articles et ateliers, et pilote ses projets clients, surtout depuis un ordinateur, parfois depuis un téléphone ;
- **le client**, une organisation représentée par un ou plusieurs interlocuteurs, qui se connecte de temps en temps pour suivre l'avancement, valider une phase ou échanger ;
- **le membre**, un développeur qui lit les articles et les ateliers et les commente.

## Product Purpose

Le site personnel de SOCGNA Childéric, ingénieur logiciel en recherche d'emploi à l'international. Il existe parce que les CV et les portfolios classiques survolent les projets : ils ne montrent ni la contribution personnelle, ni les décisions, ni la démarche. Chaque candidature oblige en plus à réécrire un CV à la main, sans savoir ensuite s'il a été lu.

Le site permet de :

- présenter les projets en profondeur, en études de cas lisibles en 30 secondes puis approfondies pour un expert ;
- composer en quelques minutes une présentation de CV par candidature, à partir d'un catalogue unique, puis suivre ce que le recruteur invité a consulté ;
- publier des articles et des ateliers de programmation ;
- accueillir les clients freelance dans un espace de suivi de projet ;
- tout administrer depuis un tableau de bord.

Le succès se mesure à l'obtention d'entretiens. Les critères vérifiables sont dans `docs/PRD.md`.

## Positioning

**Ingénieur logiciel et architecte qui reste développeur** : applications métier et systèmes d'information, architecture (DDD, architecture hexagonale, CQRS), intégration, production et CI/CD.

Deux choses distinguent le site d'un portfolio voisin :

1. **Le site est lui-même une preuve.** C'est un produit complet, écrit en Rust de bout en bout, découpé en contextes métier dont le compilateur fait respecter les frontières. Un expert peut juger le niveau sur le site autant que dans ce qu'il raconte.
2. **Il rend visible la contribution personnelle**, ce qui la sépare du travail d'équipe : les décisions portées, les alternatives écartées, les difficultés surmontées. Les autres portfolios montrent des captures d'écran et des listes de technologies.

## Operating Context

- **Le recruteur** arrive par un e-mail d'invitation, par un lien dans un CV PDF, une candidature ou un profil LinkedIn, souvent sur mobile pour le premier tri, sur ordinateur pour l'examen technique. Il compare plusieurs candidats en peu de temps et peut transmettre le lien ou le PDF à un collègue.
- **Le propriétaire** prépare ses candidatures en série : bancaire, pétrolier, éditeurs de logiciels, cabinets de conseil, au Cameroun, en Europe et à distance. Chaque offre demande un angle différent : backend, full stack, frontend, applications métier, DevOps.
- **Le client** consulte l'espace de façon ponctuelle, entre deux échanges, pour valider une phase, déposer un document ou répondre à un message.
- **Le membre** lit des contenus longs et techniques : code, formules, diagrammes.

## Capabilities and Constraints

- Site multipage et bilingue (français et anglais, langue dans l'adresse) ; seule la page d'accueil raconte une histoire au défilement : « le voyage d'une requête », une bille qui parcourt une planche d'architecte de l'interface aux données, guidée par une figurine 3D stylisée du propriétaire.
- Le texte de chaque page s'affiche avant la 3D ; une image fixe remplace la scène quand l'appareil ne peut pas l'afficher.
- Comptes sans mot de passe, quatre rôles : propriétaire, recruteur sur invitation, client sur invitation, membre en inscription libre.
- Visibilité public / restreint / privé, appliquée à chaque contenu et à chaque section.
- Contenus écrits dans un éditeur visuel par blocs (code, formules, figures, encadrés, blocs d'étude de cas).
- Événements saisonniers administrables qui changent la couleur d'accent, un bandeau et les décorations de l'accueil.
- Trois registres d'interface dans un même produit : la vitrine (accueil, projets, blog, ateliers), l'espace client (outil de suivi de projet) et l'administration (outil dense, éditeur par blocs).
- Contraintes techniques : tout en Rust, rendu côté serveur puis hydratation, hébergement sur un VPS. Les détails sont dans `docs/ARCHITECTURE.md`.
- Périmètre détaillé, user stories et exclusions : `docs/PRD.md`.
- **Non décidé :** le nom de domaine.

## Brand Commitments

- **Nom :** le site porte le nom du propriétaire, « SOCGNA Childéric » (forme complète : SOCGNA KOUYEM Childéric), comme ses CV.
- **Voix :** posée, rigoureuse et concrète, à l'image de ses CV et lettres. On parle de règles métier, de fiabilité, de maintenabilité, de décisions et de leur raison. Pas d'emphase marketing ni de superlatifs.
- **Le français est la langue de référence ;** l'anglais du propriétaire est de niveau B1, donc les textes anglais doivent être relus avant publication.

## Evidence on Hand

- **Parcours réel** (CV et lettres de motivation du propriétaire, conservés hors du dépôt) : plus de 5 ans d'expérience. Le propriétaire a été Technical Lead d'une équipe de 4 développeurs et a défini une architecture de référence adoptée sur plusieurs projets. Il a travaillé comme consultant en modernisation de SI et comme ingénieur full stack sur des systèmes distribués, et il est diplômé ingénieur en génie informatique (2021).
- **Projets professionnels :** une dizaine de projets nommés dans les CV, chez des employeurs et des clients. **La visibilité publique de chaque projet est décidée au cas par cas** (public, client anonymisé, ou réservé aux recruteurs invités) ; aucun n'est publié sans accord explicite.
- **Chiffres réels disponibles :** ceux qui figurent dans les CV, par exemple un temps de diagnostic des incidents réduit de 40 %, une marketplace de plus de 10 000 produits ou une équipe de 4 développeurs encadrée. Ne jamais en inventer d'autres.
- **Ce dépôt** est lui-même une étude de cas disponible : architecture en contextes métier, lints stricts, tests.
- **Absents, à ne pas fabriquer :** témoignages de clients ou de collègues, logos d'entreprises, photos (le propriétaire fournira ses photos pour la figurine 3D), captures d'écran de projets, chiffres d'audience.

## Product Principles

1. **La preuve avant l'affirmation.** Chaque compétence revendiquée renvoie à un projet, une décision ou du code ; le site lui-même en est la première démonstration.
2. **Deux vitesses de lecture.** L'essentiel tient en 30 secondes pour le chargé de recrutement ; le détail est là, sans encombrer, pour l'expert.
3. **La contribution personnelle est explicite.** Ce que le propriétaire a fait se distingue toujours de ce que l'équipe a fait.
4. **Le spectacle ne bloque jamais la lecture.** La 3D et les événements enrichissent l'accueil ; ils ne retardent ni ne masquent aucun contenu.
5. **Rien de confidentiel par défaut.** Ce qui touche un client ou un employeur est restreint tant qu'il n'a pas été explicitement ouvert.

## Accessibility & Inclusion

- Pages publiques à au moins 95/100 sur les outils de mesure standards en accessibilité et en référencement (critère du PRD).
- Animations désactivées quand le visiteur préfère moins de mouvement ; une alternative fixe à la 3D.
- Lecteurs internationaux, connexions mobiles lentes (4G) : le texte s'affiche en moins de 2 secondes.
