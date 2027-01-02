# PRD — Site personnel de SOCGNA Childéric

## Problème

Un développeur expérimenté, en recherche d'emploi partout dans le monde, peine à faire reconnaître la valeur réelle de son travail. Les CV et les portfolios classiques survolent les projets : quelques captures d'écran et une liste de technologies. Ils ne montrent ni sa contribution personnelle, ni ses décisions, ni sa démarche. Un recruteur ne voit donc pas ce qui le distingue.

Chaque candidature l'oblige en plus à réécrire son CV à la main pour mettre en avant le bon angle. Une fois le CV envoyé, il ignore s'il a été lu et ce qui a retenu l'attention, donc quand relancer.

À côté de sa recherche, il mène des missions pour des clients à travers des échanges dispersés entre e-mails, messageries et outils de suivi propres à chaque projet. Le client manque de visibilité sur l'avancement, et une collaboration interrompue est difficile à reprendre.

La recherche d'emploi en cours rend le premier problème urgent. Le second vient ensuite.

## Solution

Un site personnel multipage, en français et en anglais, qui sert à la fois de vitrine, d'outil de candidature et d'espace de collaboration.

- **Une vitrine qui marque les esprits.** La page d'accueil raconte « le voyage d'une requête » : une bille parcourt un circuit dessiné comme une planche d'architecte, de l'interface jusqu'aux données, puis revient avec la réponse. Chaque étape présente une facette du métier du propriétaire, guidée par un personnage 3D à son image. Le décor change selon la saison.
- **Des projets présentés en profondeur.** Chaque projet est une étude de cas : l'essentiel en 30 secondes pour un premier tri, puis le dossier complet pour un expert (contexte, contribution personnelle, architecture, décisions, difficultés, résultats).
- **Un CV adapté à chaque candidature.** Le propriétaire tient un catalogue unique de son parcours et compose en quelques minutes une présentation pour chaque candidature. Il invite le recruteur, qui la consulte sur le site ou la télécharge en PDF, et il voit ce que le recruteur a consulté.
- **Des contenus de référence.** Des articles et des ateliers de programmation, avec code, formules et diagrammes, que les membres peuvent commenter.
- **Un espace client.** Le client suit son projet phase par phase, valide les livrables, échange avec le propriétaire et laisse des retours, qui peuvent devenir des témoignages. La collaboration peut s'arrêter puis reprendre à n'importe quelle phase.
- **Une administration complète.** Le propriétaire gère tout depuis un tableau de bord, avec un éditeur visuel par blocs, y compris les événements saisonniers qui changent l'apparence du site.

## Utilisateur cible

**Utilisateur principal : le recruteur technique.** Il travaille n'importe où dans le monde et lit en français ou en anglais. Il reçoit un lien ou une invitation et dispose de quelques minutes. Il y a en fait deux lecteurs :

- **le chargé de recrutement**, non technique, qui fait le premier tri en 30 secondes ;
- **l'expert technique** (lead développeur, CTO), qui ouvre un ou deux projets pour juger les décisions et le code.

**Utilisateurs secondaires :**

- **Le propriétaire**, développeur en recherche d'emploi et freelance. Il prépare une présentation par candidature, publie projets, articles et ateliers, et pilote ses projets clients, souvent depuis son ordinateur, parfois depuis son téléphone.
- **Le client**, une entreprise ou un particulier représenté par un ou plusieurs interlocuteurs. Il se connecte de temps en temps pour suivre l'avancement, valider une phase ou échanger.
- **Le membre**, un développeur qui lit les articles et les ateliers et vient y commenter.

## User Stories

### Vitrine et navigation

- US-1 : En tant que visiteur, je veux voir à l'arrivée sur l'accueil qui est le propriétaire, ce qu'il fait et s'il est disponible, afin de savoir en quelques secondes si le site me concerne.
- US-2 : En tant que visiteur, je veux suivre une requête de bout en bout pendant que je fais défiler l'accueil (interface, API, domaine, données, retour, réponse), le personnage 3D du propriétaire me guidant d'une étape à l'autre, afin de découvrir son métier comme une histoire.
- US-3 : En tant que visiteur, je veux voir la méthode de travail du propriétaire, du besoin à la production, sur une page dédiée, afin de comprendre comment il conduit un projet.
- US-4 : En tant que visiteur, je veux voir si le propriétaire est disponible pour un nouveau poste et pour une mission, avec la date de mise à jour, afin de savoir si le contacter maintenant.
- US-5 : En tant que propriétaire, je veux mettre à jour mes disponibilités (poste, mission) depuis l'administration, afin que l'accueil dise toujours vrai.
- US-6 : En tant que visiteur, je veux choisir un thème clair ou sombre, retenu pour mes prochaines visites, afin de lire dans le confort qui me convient.
- US-7 : En tant que visiteur qui partage le lien du site, je veux qu'un aperçu soigné s'affiche (nom, titre, disponibilité), afin que le lien donne envie d'être ouvert.
- US-8 : En tant que visiteur sur un mobile lent, je veux lire le texte de l'accueil avant que la 3D ait fini de charger, afin de ne pas attendre devant un écran vide.
- US-9 : En tant que visiteur dont l'appareil ne peut pas afficher la 3D, je veux une image fixe de la scène à la place, afin d'accéder au même contenu.
- US-10 : En tant que visiteur, je veux arriver dans ma langue (français ou anglais) selon mon navigateur, et pouvoir en changer à tout moment, afin de lire le site confortablement.
- US-11 : En tant que visiteur, je veux que chaque page ait sa propre adresse, afin de pouvoir la partager ou la retrouver.
- US-12 : En tant que visiteur qui suit un lien vers une page inexistante, je veux une page d'erreur claire avec un lien vers l'accueil, afin de ne pas rester bloqué.

### Projets

- US-13 : En tant que chargé de recrutement, je veux voir en haut de chaque projet un visuel, une accroche, le rôle, la période, la taille de l'équipe, les chiffres clés et les technologies principales, afin de juger le projet en 30 secondes.
- US-14 : En tant qu'expert technique, je veux lire le contexte, la contribution personnelle du propriétaire, l'architecture, les décisions techniques et leurs alternatives, les difficultés surmontées et les résultats, afin d'évaluer son niveau réel.
- US-15 : En tant qu'expert technique, je veux voir des extraits de code et des schémas d'architecture dans les projets, afin de juger sur pièces.
- US-16 : En tant que recruteur, je veux passer d'une technologie à tous les projets qui l'utilisent, afin de mesurer l'expérience du propriétaire sur ce point.
- US-17 : En tant que visiteur, je veux parcourir la liste des projets et la filtrer par technologie ou par type, afin de trouver ceux qui me concernent.
- US-18 : En tant que visiteur, je veux voir un message clair quand aucun projet ne correspond à mon filtre, afin de comprendre que la liste n'est pas en panne.
- US-19 : En tant que recruteur invité, je veux voir les parties d'un projet qui me sont réservées (code, nom du client), afin d'accéder à plus que le public.

### CV et candidatures

- US-20 : En tant que propriétaire, je veux saisir une seule fois mes expériences, formations, compétences, projets et certifications dans un catalogue, afin de ne jamais dupliquer mon parcours.
- US-21 : En tant que propriétaire, je veux rédiger plusieurs descriptions d'une même expérience selon l'angle (par exemple backend, DevOps, encadrement), afin de l'adapter à chaque poste.
- US-22 : En tant que propriétaire, je veux composer une présentation pour une candidature (titre, accroche, langue, éléments choisis, ordre, angle ou texte propre à chaque élément), afin de cibler le poste visé.
- US-23 : En tant que propriétaire, je veux dupliquer une présentation existante, afin de préparer rapidement une candidature proche.
- US-24 : En tant que propriétaire, je veux inviter un recruteur en lui attribuant une présentation et une date d'expiration, afin de contrôler ce qu'il voit et pendant combien de temps.
- US-25 : En tant que propriétaire, je veux que la présentation reçue par un recruteur soit figée au moment de l'envoi, afin de toujours savoir ce qu'il a vu, même si je modifie mon catalogue ensuite.
- US-26 : En tant que recruteur, je veux ouvrir ma présentation en un clic depuis l'e-mail d'invitation, sans créer de mot de passe, afin d'accéder au contenu sans friction.
- US-27 : En tant que recruteur, je veux télécharger ma présentation en PDF, afin de la transmettre ou de l'archiver.
- US-28 : En tant que recruteur dont l'invitation a expiré ou a été révoquée, je veux un message clair m'indiquant comment recontacter le propriétaire, afin de ne pas tomber sur une page vide.
- US-29 : En tant que propriétaire, je veux voir l'historique de consultation de chaque invitation (pages vues, projets ouverts, PDF téléchargé, dernière visite), afin de savoir quand relancer et ce qui a retenu l'attention.
- US-30 : En tant que recruteur, je veux être informé dans l'invitation que mes consultations sont suivies, afin de pouvoir y consentir en connaissance de cause.
- US-31 : En tant que propriétaire, je veux révoquer ou prolonger une invitation, afin d'arrêter ou d'étendre un accès.
- US-32 : En tant que visiteur, je veux consulter un CV public, afin d'avoir un aperçu du parcours sans invitation.
- US-33 : En tant que recruteur, je veux imprimer un CV ou l'enregistrer en PDF sur une page A4 propre, afin de le joindre à un dossier de candidature.

### Comptes et connexion

- US-34 : En tant que propriétaire, je veux me connecter uniquement avec une passkey, afin que le compte qui contrôle tout soit protégé au maximum.
- US-35 : En tant que propriétaire, je veux disposer de codes de secours imprimables, afin de récupérer mon compte si je perds mon appareil.
- US-36 : En tant que recruteur ou client, je veux me reconnecter par une passkey ou par un lien reçu par e-mail, afin de ne gérer aucun mot de passe.
- US-37 : En tant que visiteur, je veux devenir membre par un lien reçu par e-mail ou avec mon compte GitHub ou Google, afin de commenter.
- US-38 : En tant qu'utilisateur, je veux qu'un lien de connexion expiré ou déjà utilisé me propose d'en recevoir un nouveau, afin de ne pas rester bloqué.
- US-39 : En tant qu'utilisateur, je veux un seul compte même si j'ai plusieurs rôles (par exemple recruteur et client), afin de ne pas jongler entre plusieurs accès.
- US-40 : En tant qu'utilisateur, je veux gérer mon compte (nom affiché, langue, passkeys, notifications), afin de l'adapter à mes préférences.
- US-41 : En tant qu'utilisateur, je veux exporter mes données ou supprimer mon compte, afin d'exercer mes droits sur mes données personnelles.

### Visibilité

- US-42 : En tant que propriétaire, je veux régler la visibilité de chaque contenu et de chaque section (public, restreint à des publics que je choisis, privé), afin de contrôler qui voit quoi.
- US-43 : En tant que propriétaire, je veux que mes coordonnées ne soient visibles que des recruteurs et des clients, afin de les protéger du public.
- US-44 : En tant que visiteur, je veux ne jamais voir d'indice d'un contenu qui ne m'est pas destiné, afin que la navigation reste propre.

### Articles, ateliers et éditeur

- US-45 : En tant que propriétaire, je veux écrire dans un éditeur visuel par blocs où le texte apparaît déjà mis en forme, avec des raccourcis de saisie, afin d'écrire vite et sans syntaxe à retenir.
- US-46 : En tant que propriétaire, je veux insérer des blocs de code, de formules, de figures et de diagrammes, et voir leur rendu à leur place pendant que j'édite, afin d'expliquer des concepts techniques.
- US-47 : En tant que propriétaire, je veux insérer des encadrés (note, avertissement, exercice), afin de structurer mes ateliers.
- US-48 : En tant que propriétaire, je veux insérer des blocs propres aux études de cas (chiffre clé, décision technique, avant/après, chronologie, carte de technologie), afin de présenter mes projets de façon professionnelle.
- US-49 : En tant que propriétaire, je veux enregistrer un brouillon privé et le publier plus tard, afin de préparer mes contenus à l'avance.
- US-50 : En tant que propriétaire, je veux être averti quand une figure est trop lourde pour être affichée, afin de la corriger avant publication.
- US-51 : En tant que propriétaire, je veux ajouter la traduction d'un contenu dans l'autre langue, afin de toucher les deux publics.
- US-52 : En tant que visiteur, je veux être prévenu quand un contenu n'existe pas dans ma langue et pouvoir le lire dans l'autre, afin de ne pas manquer de contenu.
- US-53 : En tant que visiteur, je veux parcourir les articles et les ateliers par thème, afin de trouver ce qui m'intéresse.
- US-54 : En tant que lecteur, je veux télécharger un article ou un atelier en PDF, afin de le lire hors ligne.
- US-55 : En tant que propriétaire, je veux modifier les pages du site (accueil, à propos, services) avec le même éditeur, afin de tout gérer sans toucher au code.
- US-56 : En tant que propriétaire, je veux marquer des articles « à la une », afin de choisir ceux que l'accueil met en avant.
- US-57 : En tant que propriétaire, je veux tenir une bibliothèque de citations (texte, auteur, œuvre, date, traduction) et les associer aux étapes de l'accueil, afin d'illustrer chaque étape par une lecture.
- US-58 : En tant que visiteur, je veux découvrir une citation du carnet de lecture du propriétaire en bas de chaque page, différente d'une visite à l'autre, afin de connaître ce qui l'inspire.
- US-59 : En tant que visiteur, je veux parcourir le carnet de lecture du propriétaire (livres lus et passage retenu de chacun), afin de mieux connaître sa culture.
- US-60 : En tant que propriétaire, je veux mettre en avant sur l'accueil quelques publications marquantes de mes réseaux sociaux, afin de montrer ma présence publique.

### Commentaires

- US-61 : En tant que membre, je veux commenter un article, un atelier ou un témoignage publié, avec du texte, des liens, du code et des formules, afin de participer à la discussion.
- US-62 : En tant que membre, je veux répondre à un commentaire, afin d'échanger avec son auteur.
- US-63 : En tant que nouveau membre, je veux être informé que mon premier commentaire attend une validation, afin de ne pas croire qu'il est perdu.
- US-64 : En tant que membre, je veux corriger mon commentaire pendant 15 minutes, afin de rectifier une erreur.
- US-65 : En tant que visiteur non connecté, je veux être invité à devenir membre quand je veux commenter, afin de savoir comment participer.
- US-66 : En tant qu'utilisateur, je veux signaler un commentaire inapproprié, afin d'aider à la modération.
- US-67 : En tant que propriétaire, je veux valider, masquer ou supprimer un commentaire, et bloquer un membre, afin de garder des discussions saines.
- US-68 : En tant que membre, je veux être prévenu quand on répond à mon commentaire, afin de suivre la discussion.
- US-69 : En tant que membre qui commente trop souvent, je veux un message m'indiquant quand je pourrai recommenter, afin de comprendre le blocage.

### Espace client

- US-70 : En tant que prospect, je veux décrire mon besoin dans un formulaire de contact, afin de proposer un projet au propriétaire.
- US-71 : En tant que propriétaire, je veux accepter ou refuser une demande, puis créer l'espace du client et inviter ses interlocuteurs, afin de démarrer la collaboration.
- US-72 : En tant qu'interlocuteur client, je veux inviter mes collègues dans l'espace de mon organisation, afin qu'ils suivent aussi le projet.
- US-73 : En tant que client, je veux voir où en est mon projet parmi ses phases (analyse des besoins, analyse, conception, développement, tests, déploiement, maintenance évolutive et corrective, accompagnement, clôture), afin de savoir ce qui se passe.
- US-74 : En tant que propriétaire, je veux arrêter une collaboration à n'importe quelle phase, puis la reprendre à une autre, en commençant par un état des lieux, afin de gérer un client qui a travaillé avec quelqu'un d'autre entre-temps.
- US-75 : En tant que client, je veux valider les livrables à la fin de chaque phase, afin d'acter ce qui a été fait.
- US-76 : En tant que propriétaire, je veux piloter les tâches de chaque projet sur un tableau kanban, afin d'organiser mon travail.
- US-77 : En tant que client et propriétaire, nous voulons échanger des messages par projet, afin de garder toute la discussion au même endroit.
- US-78 : En tant que client, je veux consulter et déposer des documents versionnés (cahier des charges, maquettes, comptes rendus), afin de retrouver la bonne version.
- US-79 : En tant que client, je veux laisser un retour sur la collaboration, afin d'exprimer mon avis.
- US-80 : En tant que propriétaire, je veux publier un retour client comme témoignage, afin de valoriser mon travail.
- US-81 : En tant que propriétaire, je veux transformer un projet client en étude de cas, avec l'accord du client, afin d'enrichir mon portfolio.
- US-82 : En tant qu'utilisateur de l'espace client, je veux recevoir un e-mail pour chaque événement important (nouveau message, phase à valider, document déposé), et voir l'historique des actions du projet, afin de ne rien manquer.
- US-83 : En tant que client sans projet en cours, je veux voir un espace qui me l'indique et me propose de contacter le propriétaire, afin de ne pas tomber sur un écran vide.

### Événements saisonniers

- US-84 : En tant que propriétaire, je veux créer un événement à partir d'un modèle (Noël, Saint-Valentin, fête du travail, Pâques, fête des mères, nouvel an) ou d'une page blanche, afin de décorer le site sans effort.
- US-85 : En tant que propriétaire, je veux définir la période d'un événement (date fixe chaque année, date calculée ou date ponctuelle), afin qu'il s'active tout seul au bon moment.
- US-86 : En tant que propriétaire, je veux modifier, activer, désactiver, dupliquer et supprimer un événement, et restaurer un modèle supprimé, afin de garder la main sur le calendrier.
- US-87 : En tant que propriétaire, je veux forcer l'affichage d'un événement immédiatement, hors de sa période, afin de réagir à une occasion imprévue.
- US-88 : En tant que propriétaire, je veux personnaliser un événement (bandeau bilingue, couleur d'accent, décorations 3D placées sur des emplacements prévus, effets comme la neige ou les confettis, contenu mis en avant), afin de lui donner une identité.
- US-89 : En tant que propriétaire, je veux ajouter mes propres objets 3D à la bibliothèque de décorations, afin d'aller au-delà des décorations fournies.
- US-90 : En tant que propriétaire, je veux simuler une date pour voir le site tel qu'il apparaîtra, afin de vérifier un événement avant le jour J.
- US-91 : En tant que propriétaire, je veux qu'une priorité départage deux événements qui se chevauchent, afin que le site reste cohérent.
- US-92 : En tant que visiteur, je veux voir le site décoré pendant les fêtes et pouvoir fermer le bandeau, afin de profiter de l'ambiance sans être gêné.

### Administration

- US-93 : En tant que propriétaire, je veux un tableau de bord qui résume l'activité (invitations consultées, commentaires à modérer, demandes de contact, messages clients), afin de savoir quoi traiter en priorité.
- US-94 : En tant que propriétaire, je veux gérer l'administration depuis mon téléphone pour les actions courantes, afin de répondre même loin de mon ordinateur.
- US-95 : En tant que propriétaire, je veux une fiche par recruteur (entreprise, invitations reçues, visites, lectures), afin de retrouver tout notre échange au même endroit.
- US-96 : En tant que propriétaire, je veux créer et modifier les fiches de technologies depuis l'administration, afin de tenir mon portfolio à jour sans importer de fichiers.
- US-97 : En tant que propriétaire, je veux créer une étude de cas de zéro depuis l'administration, afin de publier un projet sans importer de fichiers.

## Critères de succès

1. Une présentation pour une nouvelle candidature est prête en moins de 15 minutes à partir d'un catalogue déjà rempli.
2. Un recruteur invité ouvre sa présentation en un clic depuis l'e-mail d'invitation, sans créer de mot de passe.
3. Le résumé d'une étude de cas est visible sans faire défiler, sur ordinateur comme sur mobile.
4. Le texte de la page d'accueil s'affiche en moins de 2 secondes sur un mobile en 4G, avant la fin du chargement de la 3D.
5. La 3D de l'accueil pèse au plus 3 Mo, code compris, se charge en moins de 5 secondes sur un mobile en 4G et s'anime à au moins 30 images par seconde.
6. 100 % des pages publiques existent en français et en anglais.
7. La présentation d'un recruteur se télécharge en PDF, fidèle à la page.
8. Les outils de mesure standards donnent au moins 95/100 en accessibilité et en référencement sur les pages publiques.
9. Le propriétaire voit, pour chaque invitation, les pages consultées, les projets ouverts, le téléchargement du PDF et la date de la dernière visite.

## Hors périmètre

**Exclu tout court**

- Les mots de passe.
- L'inscription libre des recruteurs et des clients : ils accèdent au site sur invitation uniquement.
- Les commentaires anonymes, les images dans les commentaires et les réponses imbriquées sur plusieurs niveaux.
- Plusieurs propriétaires.
- D'autres langues que le français et l'anglais.
- Une application mobile : le site web est adaptatif.
- Un personnage 3D réaliste, fidèle au visage du propriétaire : il reste stylisé.
- La messagerie en temps réel, la visioconférence, les notifications par SMS ou push.
- Une newsletter.

**Exclu de la première version, prévu ensuite**

- Devis, contrat, signature électronique, facturation et paiement en ligne.
- Le suivi du temps passé et les tickets de support avec délai de réponse.
- Les diagrammes de Gantt et PERT.
- Les intégrations GitHub, GitLab, Trello, Jira, Slack et Discord.
- Les environnements, l'état des déploiements et le dossier de passation exportable.
- L'exécution de code interactive dans les ateliers ; un lien externe en tient lieu.
- Les contenus rédigés entièrement dans un format de composition avancé, en dehors de l'éditeur par blocs.
- Le placement libre des décorations 3D à la souris.

## Décisions d'implémentation

### Navigation et langues

- La langue figure dans chaque adresse. Au premier accès, le site choisit d'après le navigateur ; ensuite, il suit le choix du visiteur ou la langue enregistrée dans son compte.
- Toutes les pages sont rendues complètes dès leur chargement ; la 3D se charge ensuite, sans bloquer la lecture.
- Seule la page d'accueil raconte une histoire au défilement ; toutes les autres pages sont des pages classiques.

### Accueil et identité

- L'accueil se lit comme une planche d'architecte : papier quadrillé, traits de crayon, cotes et outils de dessin (équerre, compas, loupe) apparaissent au fil du voyage de la requête.
- Le guide est un personnage 3D stylisé à l'image du propriétaire : lunettes, cheveux courts dégradés, chemise noire ouverte sur un tee-shirt blanc, montre au poignet gauche et bracelet vermillon au droit, seule touche de couleur. Il se tient au repos, salue, tape au clavier et suit le pointeur du regard.
- Une image fixe du personnage s'affiche d'abord ; la 3D la remplace une fois chargée. L'image reste seule si le visiteur économise ses données, si sa connexion est lente, si son appareil ne peut pas afficher la 3D ou s'il a demandé de réduire les animations.
- Le titre de l'accueil s'écrit et s'efface en boucle, au crayon et à la gomme, en alternant quatre phrases ; il reste fixe si le visiteur a demandé de réduire les animations.
- Chaque étape du voyage porte une citation (littérature, philosophie, histoire, technologie, textes religieux), avec son auteur, son œuvre et sa date ; une citation traduite le précise.
- Sur ordinateur, la barre de navigation repose en bas du premier écran comme le cartouche d'une planche, puis se fixe en haut une fois l'accueil dépassé ; sur mobile et sur les autres pages, elle reste en haut.
- Les disponibilités distinguent deux statuts, « nouveau poste » et « mission ou marché », chacun disponible, à l'écoute ou indisponible, avec la date de mise à jour ; une mention rappelle que toute proposition est lue.
- La carte de contact se termine par la signature manuscrite du propriétaire, tracée au crayon.
- Le choix de langue se fait par un menu déroulant ; il n'y a ni bascule ni interrupteur.
- Le thème sombre est noir, pas bleuté ; le passage d'un thème à l'autre se fait par une vague d'encre.
- Les messages visibles par les visiteurs ne mentionnent jamais de numéro de version.
- La page d'erreur est dessinée (rail interrompu, bille tombée) et ramène à l'accueil.

### Connexion

- Un lien de connexion est à usage unique et expire après 15 minutes.
- Une invitation expire après 14 jours si elle n'est pas utilisée.
- L'accès d'un recruteur expire par défaut 60 jours après l'invitation, et le propriétaire peut le prolonger.
- Le nombre de demandes de lien de connexion est limité par adresse e-mail et par heure.

### Projets et CV

- Une étude de cas montre d'abord le niveau 1 (visuel, accroche, repères, chiffres clés, trois à cinq technologies), puis le niveau 2.
- Le PDF d'une présentation reprend son contenu figé, dans sa langue.
- L'invitation d'un recruteur précise que ses consultations sont enregistrées et visibles du propriétaire.

### Visibilité

- Trois niveaux : public, restreint (tous les recruteurs, tous les clients, une invitation précise ou une organisation précise), privé.
- Un contenu restreint n'apparaît ni dans les listes, ni dans les recherches, ni dans le référencement pour qui n'y a pas accès.

### Commentaires

- Un seul niveau de réponse.
- Le premier commentaire d'un nouveau membre attend une validation ; les suivants sont publiés directement.
- Un commentaire est modifiable pendant 15 minutes, puis figé avec la mention « modifié ».
- Un membre peut publier au plus 10 commentaires par heure.

### Espace client

- Les phases s'affichent comme une frise, avec l'historique des arrêts et des reprises.
- La messagerie est asynchrone ; chaque nouveau message déclenche un e-mail, regroupé si plusieurs messages arrivent rapprochés.

### Événements saisonniers

- Les dates basculent à minuit selon un fuseau horaire choisi par le propriétaire.
- Quand plusieurs événements se chevauchent, seul celui de plus haute priorité s'affiche.
- Le bandeau peut être fermé par le visiteur et ne réapparaît pas pendant le même événement.

## Notes complémentaires

**Risques**

- **La 3D :** le prototype a levé le risque de poids et de fluidité (478 Kio en tout, personnage affiché en 1,9 s en 4G, stable sur mobile) ; reste à l'intégrer au voyage de la requête sans alourdir la page.
- **L'éditeur par blocs :** c'est l'une des plus grosses pièces du projet ; il sera livré par étapes, en commençant par le texte, les titres, les listes, les images et le code.
- **Le calendrier :** la recherche d'emploi impose de mettre en ligne tôt une version utile aux recruteurs, sans attendre l'espace client.

**Dépendances externes**

- Un fournisseur d'e-mails transactionnels, pour les invitations, les liens de connexion et les notifications.
- Un VPS et un stockage de fichiers.
- Les comptes GitHub et Google, pour la connexion des membres.
- La tête du personnage 3D, « Base Mesh – 01 » de Ncubate Studios, sous licence CC BY 4.0 : elle est créditée sur le site.

**Hypothèses**

- Le propriétaire fournit ses photos (de face et de profil), qui servent de référence au personnage 3D.
- Le propriétaire fournit le contenu : expériences, projets, textes. Le site les met en forme, il ne les invente pas.

**À décider plus tard**

- La place exacte du personnage 3D dans le voyage de la requête : ce qu'il fait à chaque étape.

- La façon de transformer les diagrammes écrits en texte en images.
- Les détails de l'export PDF.
