#!/bin/sh
# Dumps the database and sends the dump off site, then deletes the dumps
# older than BACKUP_KEEP_DAYS days; copies the images the media store holds
# that are not off site yet (named after their content, they never change).
set -eu

target="offsite:${BACKUP_BUCKET}/sk-website"
name="$(date -u +%Y-%m-%dT%H%M%SZ).dump"

pg_dump --format=custom --no-owner | rclone rcat "$target/$name"
rclone delete --min-age "${BACKUP_KEEP_DAYS:-30}d" "$target"
echo "backup $name sent to $target"

rclone copy "media:${BACKUP_MEDIA_BUCKET}" "offsite:${BACKUP_BUCKET}/sk-website-media"
echo "images copied to offsite:${BACKUP_BUCKET}/sk-website-media"
