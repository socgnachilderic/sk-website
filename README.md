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

L'administration est sous `/fr/admin`. La connexion (`/fr/admin/auth/sign-in`) demande l'email ou le téléphone du compte, puis un
mot de passe, un code reçu ou une passkey. En développement, `make dev`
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

Sur une base vide, ouvrir `/fr/admin` mène à l'installation
(`/fr/admin/auth/setup`) : le formulaire crée le compte propriétaire, chez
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
sur `main` est ce qui tourne. Chaque push sur `main` lance deux étapes :

- **intégration** (`.github/workflows/ci.yml`) : lints, tests, tests
  PostgreSQL, contrôle du dossier `sk-deploy` ;
- **livraison** (`.github/workflows/delivery.yml`), si tout est vert : l'image
  `ghcr.io/socgnachilderic/sk-website` est publiée sous `latest` et sous son
  commit (`sha-0123456789ab`). Seules les trois images précédentes restent,
  pour revenir en arrière.

Le déploiement automatique (Dokploy) viendra ensuite. En attendant, une
commande sur le serveur met le site à jour : `make start` (précédée de
`git pull` si `sk-deploy` a changé). Elle envoie d'abord une sauvegarde ; si
celle-ci échoue, la mise à jour s'arrête et le site en place continue.

Mise en place, une seule fois :

1. Faire pointer le domaine (et `www`) vers le serveur, ouvrir les ports 80 et
   443.
2. Après la première livraison, rendre l'image publique dans les réglages du
   paquet sur GitHub, ou connecter le serveur (`docker login ghcr.io`).
3. Sur le serveur :

   ```bash
   git clone --depth 1 https://github.com/socgnachilderic/sk-website.git
   cd sk-website/sk-deploy
   make init     # crée .env et tire les mots de passe au hasard
   nano .env     # domaine, hébergeur, serveur S3, e-mails
   make doctor   # vérifie ce qui manque
   make start    # télécharge l'image, applique les migrations, démarre
   ```

4. Déposer `sk-config.yaml` (format de `sk-config-example.yaml`) puis
   `make seed` enregistre le propriétaire ; déposer le dossier `content/`
   (format de `content-example/`) puis `make import` importe citations, carnet
   de lecture, publications, CV, études de cas et articles.

`.env`, `sk-config.yaml` et `content/` sont ignorés par Git : un `git pull` n'y
touche jamais.

Caddy obtient le certificat HTTPS. Sur un serveur qui a déjà son proxy (celui
de Dokploy, par exemple), vider `COMPOSE_PROFILES` dans `.env` : Caddy ne
démarre pas et le site répond sur `127.0.0.1:SITE_PORT`.

Revenir en arrière : dans `.env`, donner à `WEB_IMAGE` le commit d'une image
précédente (`ghcr.io/socgnachilderic/sk-website:sha-0123456789ab`), puis
`make start`. Les migrations déjà appliquées ne sont pas défaites : si l'ancienne
image ne s'en accommode pas, `make restore FILE=<nom>.dump` remet la sauvegarde
prise juste avant la mise à jour.

Images et sauvegardes vont dans un seul bucket S3 (`S3_BUCKET`, par exemple sur
une instance RustFS déjà en place). Il doit rester privé : il contient les
exports de la base, sous `backups/`. Un export part chaque nuit à 2 h 30 UTC et
avant chaque mise à jour, et reste 30 jours. Pour survivre à la perte de ce
serveur S3, les variables `BACKUP_S3_…` et `BACKUP_AWS_…` en désignent un
autre, qui reçoit aussi une copie des images.
`make backup` en envoie une tout de suite, `make backups` les liste,
`make restore` remet la dernière (`make restore FILE=<nom>.dump` une autre).
