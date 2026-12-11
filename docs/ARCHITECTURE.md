# Architecture

Ce dépôt contient le site personnel de SOCGNA Childéric, écrit entièrement en
Rust. Ce n'est pas un simple portfolio : c'est une plateforme qui présente un
profil, des projets, des articles et des ateliers techniques, administrée depuis
un tableau de bord, et que des recruteurs peuvent explorer avec un compte dédié.

## Vision produit

| Domaine | Ce que le site permet |
|---|---|
| Vitrine 3D | Page d'accueil immersive : un personnage 3D dans son bureau, animé au défilement, et une section « À propos » en hologramme. |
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
| `identity` | en place | Utilisateurs, profil du propriétaire, rôles. |
| `resume` | prévu | Expériences, formations, compétences et leurs variantes par candidature. |
| `portfolio` | prévu | Projets. |
| `blog` | prévu | Articles et commentaires. |
| `workshop` | prévu | Concepts, diagrammes, extraits de code, ateliers. |

Les sections « Resume », « Stats » et « Services » de la page d'accueil
affichent encore du contenu statique, en attendant le contexte `resume`.

## Arborescence

```
Cargo.toml                    workspace, dépendances et lints partagés
migrations/                   migrations SQL, appliquées par `sk-cli migrate`
packages/
  shared/kernel/              conventions communes : CommandHandler, QueryHandler, RepositoryError
  bc/identity/
    domain/                   User, UserProfile, Role, value objects, port UserRepository
    application/              RegisterUser, RegisterSuperuser, GetOwnerProfile
    infrastructure/           PgUserRepository
apps/
  web/                        site Leptos (rendu serveur + hydratation WebAssembly)
    src/app/                  document HTML, routeur, pages
    src/features/<contexte>/  présentation d'un contexte : view models, server functions, composants
    src/shared/components/    composants réutilisables (atoms, molecules, organisms)
    src/server/               câblage côté serveur : AppState (injection de dépendances)
    style/main.css            Tailwind CSS 4
    public/                   images et fichiers statiques
  cli/                        sk-cli : migrations et seed
docs/
```

## Décisions

- **Leptos 0.8 + Axum.** Rendu côté serveur pour un affichage immédiat et un bon
  référencement, puis hydratation pour l'interactivité. Le même crate est
  compilé deux fois : `ssr` pour le serveur, `hydrate` pour le navigateur.
- **Server functions comme seule frontière.** Le navigateur n'appelle que des
  server functions, qui délèguent aux cas d'usage. Les composants ne voient que
  des view models sérialisables, jamais des objets du domaine.
- **Injection par le contexte Leptos.** `AppState` est construit une fois au
  démarrage et fourni à chaque requête ; les handlers sont génériques sur leur
  repository, ce qui permet de les tester avec des doublures en mémoire.
- **Requêtes SQL statiques vérifiées par les tests.** `sqlx` 0.9 interdit les
  requêtes construites dynamiquement. Les requêtes ne sont pas vérifiées à la
  compilation, pour que le projet compile sans base de données ; des tests
  d'intégration les exécutent sur un vrai PostgreSQL.
- **Migrations embarquées.** `sk-cli migrate` les applique ; aucun outil externe.
- **Icônes en Rust.** `leptos_icons` + `icondata` (Ionicons) remplacent le plugin
  Tailwind en JavaScript : la chaîne de construction n'a plus besoin de Node.
- **Qualité.** Clippy `pedantic` activé sur tout le workspace, `unsafe` interdit,
  `unwrap` interdit hors tests. Chaque exception est locale et justifiée par un
  `reason`.

## Tests

| Niveau | Où | Lancement |
|---|---|---|
| Domaine | modules `tests` des value objects et entités | `cargo test --workspace` |
| Cas d'usage | handlers, avec `InMemoryUserRepository` | `cargo test --workspace` |
| Intégration | `packages/bc/*/infrastructure/tests`, sur PostgreSQL | `cargo test -p identity_infrastructure -- --ignored` |
| Présentation | view models du site | `cargo test -p sk-web --features ssr` |
