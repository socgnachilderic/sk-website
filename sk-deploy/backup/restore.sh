#!/bin/sh
# Restores a dump into the database: `restore.sh [name.dump]`, the latest one
# by default. Objects are dropped and recreated: stop the web service first.
# The images copied off site go back to the media store.
set -eu
# The image's shell is BusyBox, which knows it.
# shellcheck disable=SC3040
set -o pipefail

source="offsite:${BACKUP_BUCKET}/sk-website"
name="${1:-$(rclone lsf "$source" | sort | tail -n 1)}"
[ -n "$name" ] || { echo "no backup found in $source" >&2; exit 1; }

rclone cat "$source/$name" | pg_restore --clean --if-exists --no-owner --dbname="$PGDATABASE"
echo "restored $name"

rclone copy "offsite:${BACKUP_BUCKET}/sk-website-media" "media:${BACKUP_MEDIA_BUCKET}"
echo "images restored to media:${BACKUP_MEDIA_BUCKET}"
