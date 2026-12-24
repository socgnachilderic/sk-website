#!/usr/bin/env bash
# Checks the deployment folder in a copy: its scripts, the settings `init`
# creates, what `doctor` refuses, and the Compose file with and without Caddy.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if command -v shellcheck >/dev/null; then
  shellcheck run.sh scripts/*.sh tests/*.sh backup/*.sh
else
  echo "shellcheck is not installed: scripts not linted" >&2
fi

copy="$(mktemp --directory)"
trap 'rm -rf "$copy"' EXIT
git ls-files -z --cached --others --exclude-standard . | xargs -0 cp --parents -t "$copy"
cd "$copy"

./scripts/init.sh
[[ "$(stat -c %a .env)" == 600 ]] || { echo ".env is readable by others" >&2; exit 1; }
before="$(sha256sum .env)"
./scripts/init.sh
[[ "$(sha256sum .env)" == "$before" ]] || { echo "init changed an existing .env" >&2; exit 1; }

if ./scripts/doctor.sh >/dev/null 2>&1; then
  echo "doctor accepted settings nobody filled in" >&2
  exit 1
fi

sed -i \
  -e 's|^SITE_DOMAIN=.*|SITE_DOMAIN="site.test"|' \
  -e 's|^HOSTING_PROVIDER=.*|HOSTING_PROVIDER="A host · host.test"|' \
  -e 's|^S3_ENDPOINT_URL=.*|S3_ENDPOINT_URL="https://s3.test"|' \
  -e 's|^AWS_ACCESS_KEY_ID=.*|AWS_ACCESS_KEY_ID="key"|' \
  -e 's|^AWS_SECRET_ACCESS_KEY=.*|AWS_SECRET_ACCESS_KEY="secret"|' .env
./scripts/doctor.sh

docker compose config --services | grep -qx caddy
if COMPOSE_PROFILES="" docker compose config --services | grep -qx caddy; then
  echo "Caddy starts without the https profile" >&2
  exit 1
fi

backups_at() { docker compose config | sed -n 's/^ *RCLONE_CONFIG_BACKUPS_ENDPOINT: //p'; }
[[ "$(backups_at)" == "https://s3.test" ]] || { echo "backups do not go to the site's S3 server" >&2; exit 1; }
[[ "$(BACKUP_S3_ENDPOINT_URL=https://other.test backups_at)" == "https://other.test" ]] ||
  { echo "backups ignore the S3 server named for them" >&2; exit 1; }
echo "sk-deploy is sound."
