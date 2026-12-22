#!/usr/bin/env bash
# Replaces the database with a backup kept off site, `restore.sh [name.dump]`,
# the latest by default, and brings its images back. The site is stopped
# meanwhile, and stays stopped when the restoration fails.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

read -rp "This replaces the current data with ${1:-the latest backup}. Type 'restore' to go on: " answer
[[ "$answer" == "restore" ]] || { echo "Nothing changed."; exit 1; }

docker compose stop web
docker compose exec backup restore.sh "$@"
# A backup older than the image needs the migrations written since.
docker compose run --rm --no-deps migrate
docker compose start web
