#!/usr/bin/env bash
# Starts the site, or updates it to the latest published image, and waits
# until it answers.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

./scripts/doctor.sh

echo "Pulling the images..."
docker compose pull --ignore-buildable

# Compose stops the site before it waits for what the new one needs: what can
# fail comes first, so that a failure leaves the site in place running. An
# older image does not undo a migration, hence the backup.
echo "Backing up..."
docker compose build --quiet backup
docker compose run --rm backup backup.sh

echo "Applying the migrations..."
docker compose run --rm migrate

echo "Starting..."
docker compose up --detach --remove-orphans

echo "Waiting for the site..."
for _ in {1..30}; do
  if ./scripts/health.sh 2>/dev/null; then
    # The image just replaced lost its tag: only the site's own are removed.
    docker image prune --force \
      --filter "label=org.opencontainers.image.source=https://github.com/socgnachilderic/sk-website"
    exit 0
  fi
  sleep 2
done

echo "ERROR: the site does not answer." >&2
docker compose ps --all >&2
docker compose logs --tail=100 migrate web >&2
exit 1
