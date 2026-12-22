#!/usr/bin/env bash
# Checks what the site needs before it starts.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

errors=0
ok() { echo "OK    $1"; }
fail() { echo "ERROR $1" >&2; errors=$((errors + 1)); }
check() { # check <what is expected> <command...>
  local expected="$1"
  shift
  if "$@" >/dev/null 2>&1; then ok "$expected"; else fail "not true: $expected"; fi
}

check "Docker is running" docker info
check "Docker Compose is available" docker compose version
check "curl is available" command -v curl
if command -v systemctl >/dev/null; then
  check "Docker starts with the server" systemctl is-enabled docker
fi

if [[ -f .env ]]; then
  ok ".env exists"
  # The last value given to a setting, without its quotes.
  setting() { sed -n "s/^$1=//p" .env | tail -n 1 | tr -d '"'; }
  for name in SITE_DOMAIN POSTGRES_DB POSTGRES_USER POSTGRES_PASSWORD \
    MEDIA_S3_ACCESS_KEY MEDIA_S3_SECRET_KEY HOSTING_PROVIDER BACKUP_BUCKET \
    BACKUP_S3_ENDPOINT BACKUP_S3_ACCESS_KEY_ID BACKUP_S3_SECRET_ACCESS_KEY; do
    value="$(setting "$name")"
    example="$(sed -n "s/^$name=//p" .env.example | tr -d '"')"
    case "$name" in
      SITE_DOMAIN | HOSTING_PROVIDER) [[ "$value" != "$example" ]] || value="" ;;
    esac
    if [[ -n "$value" ]]; then ok "$name is set"; else fail "$name is not filled in"; fi
  done
  check "the Compose configuration is valid" docker compose config --quiet
else
  fail ".env is missing: run make init"
fi

if ((errors > 0)); then
  echo "$errors problem(s) found." >&2
  exit 1
fi
