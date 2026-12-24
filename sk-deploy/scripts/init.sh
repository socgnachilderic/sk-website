#!/usr/bin/env bash
# Creates .env from .env.example and draws the database's password. An
# existing .env is never touched: its password is the database's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [[ -e .env ]]; then
  echo ".env already exists: nothing changed."
  exit 0
fi

umask 077
sed \
  -e "s|^POSTGRES_PASSWORD=.*|POSTGRES_PASSWORD=\"$(openssl rand -hex 32)\"|" \
  .env.example > .env.new
mv .env.new .env

echo ".env created. Fill in the domain, the S3 server and the host, then: make doctor"
