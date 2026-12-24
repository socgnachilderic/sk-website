#!/usr/bin/env bash
# Backs up and restores a small database with a real S3 server (RustFS): first
# in the site's bucket, then on another server, where the images follow.
# The variables in single quotes are the container's.
# shellcheck disable=SC2016
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

copy="$(mktemp --directory)"
trap 'cd "$copy" && docker compose down --volumes >/dev/null 2>&1; rm -rf "$copy"' EXIT
git ls-files -z --cached --others --exclude-standard . | xargs -0 cp --parents -t "$copy"
cd "$copy"

./scripts/init.sh
sed -i \
  -e 's|^COMPOSE_PROFILES=.*|COMPOSE_PROFILES=""|' \
  -e 's|^S3_ENDPOINT_URL=.*|S3_ENDPOINT_URL="http://s3:9000"|' \
  -e 's|^AWS_ACCESS_KEY_ID=.*|AWS_ACCESS_KEY_ID="test-key"|' \
  -e 's|^AWS_SECRET_ACCESS_KEY=.*|AWS_SECRET_ACCESS_KEY="test-secret"|' .env
echo 'COMPOSE_PROJECT_NAME="sk-backup-test"' >> .env
# One server under two names stands for two servers.
cat > compose.override.yaml <<'YAML'
services:
  s3:
    image: rustfs/rustfs:1.0.3
    environment:
      RUSTFS_ACCESS_KEY: test-key
      RUSTFS_SECRET_KEY: test-secret
    networks:
      default:
        aliases: [other-s3]
    healthcheck:
      test: ["CMD-SHELL", "curl -sf http://127.0.0.1:9000/health"]
      interval: 2s
      retries: 30
YAML

in_backup() { docker compose run --rm -T backup "$@"; }
sql() { docker compose exec -T postgres psql --username sk_website --tuples-only --no-align --command "$1"; }
expect() { # expect <what is checked> <expected> <found>
  [[ "$2" == "$3" ]] || { echo "$1: expected '$2', found '$3'" >&2; exit 1; }
  echo "OK    $1"
}
restores_the_database() {
  sql "UPDATE kept SET word = 'lost'" >/dev/null
  in_backup restore.sh
  expect "the database comes back ($1)" "first" "$(sql 'SELECT word FROM kept')"
}

docker compose build --quiet backup
docker compose up --detach --wait postgres s3
sql "CREATE TABLE kept AS SELECT 'first' AS word" >/dev/null

in_backup backup.sh
restores_the_database "the site's bucket"

in_backup sh -c 'echo pixels | rclone rcat "images:$BACKUP_IMAGES_BUCKET/image.png"'
sed -i \
  -e 's|^BACKUP_S3_ENDPOINT_URL=.*|BACKUP_S3_ENDPOINT_URL="http://other-s3:9000"|' \
  -e 's|^BACKUP_S3_BUCKET=.*|BACKUP_S3_BUCKET="elsewhere"|' .env
in_backup backup.sh
expect "only the images are copied" "image.png" \
  "$(in_backup sh -c 'rclone lsf --recursive --files-only "backups:elsewhere/backups/images"')"

in_backup sh -c 'rclone deletefile "images:$BACKUP_IMAGES_BUCKET/image.png"'
restores_the_database "another server"
expect "the images come back" "pixels" \
  "$(in_backup sh -c 'rclone cat "images:$BACKUP_IMAGES_BUCKET/image.png"')"
