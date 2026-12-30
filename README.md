# sk-website

Site personnel de SOCGNA Childéric, entièrement en Rust : Leptos, Axum,
PostgreSQL. L'architecture est décrite dans [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

> **Tous droits réservés.** Ce dépôt est public pour être lu, notamment par
> les recruteurs. Il n'est pas libre : le copier, l'exécuter, le déployer,
> le modifier ou en réutiliser une partie (code, design, textes, dessins,
> personnage 3D) demande mon accord écrit. Voir [LICENSE](LICENSE).

## Prérequis

- Rust avec la cible WebAssembly (version fixée et installée par `rust-toolchain.toml`)
- [`cargo-leptos`](https://github.com/leptos-rs/cargo-leptos) : `cargo install cargo-leptos --locked`
- Docker, pour PostgreSQL

Tailwind CSS est téléchargé et exécuté par `cargo-leptos` : Node n'est pas nécessaire.

## Démarrer

Le `Makefile` regroupe les commandes courantes ; `make` seul les liste.

```bash
cp .env.example .env
cp sk-config-example.yaml sk-config.yaml
cp -r content-example content          # citations, carnet, publications, CV et études de cas, à adapter
make db                                # PostgreSQL local (conteneur sk-dev-db, port 55432)
make migrate seed import               # schéma, comptes et tous les contenus de content/
apps/cli/geonames/fetch.sh             # villes GeoNames (environ 12 Mo, une fois)
DATABASE_URL=postgres://postgres:test@127.0.0.1:55432/sk_setup cargo run -p sk-cli -- import-cities \
  --cities apps/cli/geonames/data/cities5000.txt \
  --regions apps/cli/geonames/data/admin1CodesASCII.txt
make dev                               # base, boîte mail, stockage des images, migrations puis serveur de développement
make down                              # arrête le serveur, la base, la boîte mail et le stockage des images
```

`make dev-offline` lance le serveur sans le fournisseur d'identité : le site
vérifie alors lui-même les mots de passe. Les réglages de la base se changent à
l'appel (`make dev DB_PORT=5433 DB_NAME=…`).

Le site est servi sur <http://localhost:3100>. Les passkeys exigent un nom de
domaine : ouvrez `localhost`, pas `127.0.0.1`. Sans empreinte dans les noms de
fichiers (`LEPTOS_HASH_FILES=false`), chaque reconstruction est servie aussitôt.

Tout le monde se connecte sur `/fr/sign-in` ; le propriétaire arrive ensuite
dans l'atelier (`/fr/admin`), les autres sur leur compte. Sans la session du
propriétaire, l'atelier répond « page introuvable ». La connexion demande
l'email ou le téléphone du compte, puis un mot de passe, un code reçu ou une passkey. En développement, `make dev`
démarre aussi une boîte mail locale (maildev, conteneur `sk-dev-mail`) : les
codes, les invitations et les liens de connexion y arrivent, lisibles sur
<http://localhost:51080>, et rien ne sort de la machine. En production,
`SMTP_URL` et `MAIL_FROM` les envoient. Le mot de passe se définit depuis le
compte. Les images des articles vont dans un RustFS local (conteneur
`sk-dev-media`, port 59000, console sur <http://localhost:59001>), que
`make dev` démarre et dont il passe les clés au site.

Avec `IDP_TYPE=casdoor` et les réglages `IDP_*` de `.env.example`, Casdoor
vérifie d'abord les mots de passe et les codes, et le compte du site est lié à
son utilisateur. Si Casdoor ne répond pas (pas de réseau, instance arrêtée), le
site prend le relais : il garde une copie du dernier mot de passe accepté et
envoie ses propres codes. Sans `IDP_TYPE`, le site se connecte seul.

Un visiteur devient membre sur `/fr/join`, par un lien reçu par e-mail ou avec
un compte tenu ailleurs. Google et GitHub se règlent dans Casdoor, jamais sur
le site : créer le fournisseur dans sa console, l'ajouter à l'application avec
la connexion et l'inscription permises, et déclarer `<SITE_URL>/auth/callback`
dans les adresses de retour de l'application. Le bouton apparaît de lui-même,
cinq minutes plus tard au plus.

Sur une base vide, ouvrir `/fr/admin` mène à l'installation
(`/fr/setup`) : le formulaire crée le compte propriétaire, chez
Casdoor aussi. Le pays et la ville se cherchent dans la liste des pays
(keshvar) et dans les villes de plus de 5 000 habitants de GeoNames
(CC BY 4.0), importées par `sk-cli import-cities` ; le numéro de téléphone est
vérifié et mis en forme selon son pays (phonenumber).

Pour enregistrer une première passkey sur le compte du propriétaire, imprimer
le lien suivant puis l'ouvrir dans les 15 minutes :

```bash
cargo run -p sk-cli -- passkey-link
```

Le compte affiche ensuite dix codes de secours à imprimer, et mène à
l'administration des disponibilités.

Le panneau d'invitation propose les recruteurs déjà invités et leurs
entreprises, tirés de l'index de recherche que chaque invitation complète.
Après une restauration de la base, le reconstruire :

```bash
cargo run -p sk-cli -- reindex
```

## Personnage 3D

Les fichiers du personnage (`apps/web/public/character/`) sont versionnés : le
site se construit sans les outils 3D. Pour les refaire :

```bash
apps/web/character/fetch.sh                        # une fois : three.js, esbuild, gltfpack, figés et vérifiés
apps/web/character/build.sh character SOURCE.zip   # le modèle, depuis « Base Mesh – 01 » (Blender 5)
apps/web/character/build.sh                        # le reste : matcaps, code, images fixes (Google Chrome)
```

## Vérifier

`make fmt` met le code en forme : `rustfmt`, puis des lignes vides autour des
structures de contrôle, que `rustfmt` ne sait pas ajouter. `make verify`
vérifie le formatage et lance les trois passes de Clippy et les tests ;
`make test-db`, les tests d'intégration sur PostgreSQL. En détail :

```bash
cargo fmt --all --check
python3 tools/spacing/spacing.py --check   # lignes vides autour des if, for, match…
cargo clippy --workspace --all-targets
cargo clippy -p sk-web --all-targets --features ssr
cargo clippy -p sk-web --lib --features hydrate --target wasm32-unknown-unknown
cargo test --workspace
cargo test -p sk-web --features ssr
cargo test --workspace -- --ignored   # tests d'intégration : PostgreSQL et DATABASE_URL
```

L'intégration continue (`.github/workflows/ci.yml`) lance ces commandes à chaque
pull request et à chaque push sur `main`.

## Déployer

Il n'y a qu'un serveur, la production, et pas de numéro de version : ce qui est
sur `main` est ce qui tourne. Deux pipelines :

- `.github/workflows/ci.yml` contrôle chaque **pull request** et ne publie rien ;
- `.github/workflows/cd.yml` part à chaque **fusion sur `main`**.

Le second enchaîne trois étapes ; un échec arrête les suivantes :

- **intégration** : les contrôles de `ci.yml` (lints, tests, tests PostgreSQL,
  dossier `sk-deploy`), refaits sur `main`, qui a pu avancer depuis la pull
  request ;
- **livraison** : l'image `ghcr.io/socgnachilderic/sk-website` est publiée sous
  `latest` et sous son commit (`sha-0123456789ab`). Seules les trois images
  précédentes restent, pour revenir en arrière ;
- **déploiement**, si les secrets GitHub ci-dessous existent : GitHub demande à
  Dokploy de déployer l'image, puis attend que le site la serve.

Réglages du service dans Dokploy (type Compose, fichier
`./sk-deploy/compose.yaml`, branche `main`) :

- **Auto Deploy** activé, avec le déclencheur **tag** : Dokploy ignore ainsi les
  push, qui arrivent avant que l'image soit prête, et n'obéit qu'au webhook ;
- **Command** (onglet Advanced), qui sauvegarde et migre avant de remplacer le
  site, comme `run.sh` :

  ```text
  compose -f sk-deploy/compose.yaml pull --ignore-buildable && docker compose -f sk-deploy/compose.yaml build --quiet backup && docker compose -f sk-deploy/compose.yaml run --rm -T backup backup.sh && docker compose -f sk-deploy/compose.yaml run --rm -T migrate && docker compose -f sk-deploy/compose.yaml up -d --remove-orphans
  ```

- **Environment** : les variables de `sk-deploy/.env.example`, sans
  `COMPOSE_PROFILES`, avec `COMPOSE_PROJECT_NAME` égal à l'App Name du service.

Secrets GitHub : `DOKPLOY_WEBHOOK_URL` (l'adresse affichée dans l'onglet
Deployments, en HTTPS ; elle ne sait que redéployer ce service) et
`PRODUCTION_URL` (l'adresse du site). Sans le premier, l'image est publiée mais
pas déployée.

Pour essayer la construction de l'image sans la publier, par exemple avant de
changer de version de Rust : `gh workflow run CD --ref <branche>`.

Sans Dokploy, une commande sur le serveur met le site à jour : `make start`
(précédée de `git pull` si `sk-deploy` a changé). Dans les deux cas, une
sauvegarde part d'abord ; si elle échoue, la mise à jour s'arrête et le site en
place continue.

`make backup` en envoie une tout de suite, `make backups` les liste,
`make restore` remet la dernière (`make restore FILE=<nom>.dump` une autre).
