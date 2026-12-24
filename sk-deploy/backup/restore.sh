#!/bin/sh
# Restores a dump into the database: `restore.sh [name.dump]`, the latest one
# by default. Objects are dropped and recreated: stop the web service first.
# The images copied to another server go back to the site's.
set -eu
# The image's shell is BusyBox, which knows it.
# shellcheck disable=SC3040
set -o pipefail

source="backups:${BACKUP_BUCKET}/backups/database"
name="${1:-$(rclone lsf "$source" | sort | tail -n 1)}"
[ -n "$name" ] || { echo "no backup found in $source" >&2; exit 1; }

rclone cat "$source/$name" | pg_restore --clean --if-exists --no-owner --dbname="$PGDATABASE"
echo "restored $name"

if [ "$RCLONE_CONFIG_BACKUPS_ENDPOINT" != "$RCLONE_CONFIG_IMAGES_ENDPOINT" ]; then
  rclone copy "backups:${BACKUP_BUCKET}/backups/images" "images:${BACKUP_IMAGES_BUCKET}"
  echo "images restored to images:${BACKUP_IMAGES_BUCKET}"
fi
