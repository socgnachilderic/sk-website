# sk-website

Site personnel de SOCGNA Childéric, entièrement en Rust : Leptos, Axum,
PostgreSQL. L'architecture est décrite dans [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

> **Tous droits réservés.** Ce dépôt est public pour être lu, notamment par
> les recruteurs. Il n'est pas libre : le copier, l'exécuter, le déployer,
> le modifier ou en réutiliser une partie (code, design, textes, dessins,
> personnage 3D) demande mon accord écrit. Voir [LICENSE](LICENSE).

## Prérequis

- Rust stable avec la cible WebAssembly (installée par `rust-toolchain.toml`)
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

`make verify` lance le formatage, les trois passes de Clippy et les tests ;
`make test-db`, les tests d'intégration sur PostgreSQL. En détail :

```bash
cargo fmt --all --check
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

Le site tourne sur un VPS avec Docker. Chaque push sur `main` qui passe les
vérifications construit l'image, la publie sur le registre GitHub
(`ghcr.io/socgnachilderic/sk-website`) puis la déploie.

Mise en place, une seule fois :

1. Faire pointer le domaine (et `www`) vers le VPS, ouvrir les ports 80 et 443.
2. Sur le VPS, copier le dossier `deploy/` dans `/srv/sk-website/deploy`, puis
   `cp .env.example .env` et le remplir : domaine, mots de passe PostgreSQL,
   clés du stockage des images (RustFS, qui tourne sur le VPS ; le site crée
   son bucket), stockage S3 des sauvegardes.
3. `docker compose up -d` : Caddy obtient le certificat HTTPS, les migrations
   s'appliquent, le site démarre. Enregistrer ensuite le propriétaire à partir
   d'un `sk-config.yaml` (même format que `sk-config-example.yaml`) :
   `docker compose run --rm -v ./sk-config.yaml:/app/sk-config.yaml:ro migrate sk-cli seed --config /app/sk-config.yaml`,
   puis importer les citations de l'accueil de la même façon :
   `docker compose run --rm -v ./quotes.yaml:/app/quotes.yaml:ro migrate sk-cli import-quotes --file /app/quotes.yaml`,
   le carnet de lecture et les publications :
   `docker compose run --rm -v ./reading.yaml:/app/reading.yaml:ro migrate sk-cli import-reading --file /app/reading.yaml`,
   `docker compose run --rm -v ./posts.yaml:/app/posts.yaml:ro migrate sk-cli import-posts --file /app/posts.yaml`,
   le CV :
   `docker compose run --rm -v ./resume.yaml:/app/resume.yaml:ro migrate sk-cli import-resume --file /app/resume.yaml`,
   les études de cas :
   `docker compose run --rm -v ./portfolio:/app/portfolio:ro migrate sk-cli import-portfolio --folder /app/portfolio`,
   et, s'il y en a hors de l'éditeur, les articles :
   `docker compose run --rm -v ./articles:/app/articles:ro migrate sk-cli import-articles --folder /app/articles`.
4. Dans GitHub, environnement `production`, ajouter les secrets
   `DEPLOY_HOST`, `DEPLOY_USER`, `DEPLOY_SSH_KEY` (clé privée d'un utilisateur
   du VPS membre du groupe `docker`) et `DEPLOY_KNOWN_HOSTS`
   (`ssh-keyscan <hôte>`).

Sauvegardes : le service `backup` envoie chaque nuit, à 2 h 30 UTC, un export
de la base sur le stockage S3 et garde 30 jours d'historique ; il y copie aussi
les images qui n'y sont pas encore (nommées d'après leur contenu, elles ne
changent jamais). Restaurer remet la base, puis les images. Pour restaurer
(le service `web` arrêté) :

```bash
docker compose stop web
docker compose exec backup restore.sh            # la plus récente
docker compose exec backup restore.sh <nom>.dump  # une sauvegarde précise
docker compose start web
```
