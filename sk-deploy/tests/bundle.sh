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
  -e 's|^BACKUP_S3_ACCESS_KEY_ID=.*|BACKUP_S3_ACCESS_KEY_ID="key"|' \
  -e 's|^BACKUP_S3_SECRET_ACCESS_KEY=.*|BACKUP_S3_SECRET_ACCESS_KEY="secret"|' .env
./scripts/doctor.sh

docker compose config --services | grep -qx caddy
if COMPOSE_PROFILES="" docker compose config --services | grep -qx caddy; then
  echo "Caddy starts without the https profile" >&2
  exit 1
fi
echo "sk-deploy is sound."
