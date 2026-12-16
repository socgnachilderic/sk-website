#!/bin/sh
# Dumps the database and sends the dump off site, then deletes the dumps
# older than BACKUP_KEEP_DAYS days.
set -eu

target="offsite:${BACKUP_BUCKET}/sk-website"
name="$(date -u +%Y-%m-%dT%H%M%SZ).dump"

pg_dump --format=custom --no-owner | rclone rcat "$target/$name"
rclone delete --min-age "${BACKUP_KEEP_DAYS:-30}d" "$target"
echo "backup $name sent to $target"
