#!/bin/sh
# Restores a dump into the database: `restore.sh [name.dump]`, the latest one
# by default. Objects are dropped and recreated: stop the web service first.
set -eu

source="offsite:${BACKUP_BUCKET}/sk-website"
name="${1:-$(rclone lsf "$source" | sort | tail -n 1)}"
[ -n "$name" ] || { echo "no backup found in $source" >&2; exit 1; }

rclone cat "$source/$name" | pg_restore --clean --if-exists --no-owner --dbname="$PGDATABASE"
echo "restored $name"
