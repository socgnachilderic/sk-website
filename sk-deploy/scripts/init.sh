#!/usr/bin/env bash
# Creates .env from .env.example and draws the secrets this server keeps to
# itself. An existing .env is never touched: its password is the database's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [[ -e .env ]]; then
  echo ".env already exists: nothing changed."
  exit 0
fi

umask 077
sed \
  -e "s|^POSTGRES_PASSWORD=.*|POSTGRES_PASSWORD=\"$(openssl rand -hex 32)\"|" \
  -e "s|^MEDIA_S3_SECRET_KEY=.*|MEDIA_S3_SECRET_KEY=\"$(openssl rand -hex 32)\"|" \
  .env.example > .env.new
mv .env.new .env

echo ".env created. Fill in the domain, the backups and the host, then: make doctor"
