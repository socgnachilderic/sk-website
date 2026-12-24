#!/bin/sh
# Dumps the database and sends the dump to the S3 server of the backups, then
# deletes the dumps older than BACKUP_KEEP_DAYS days. When that server is not
# the one holding the images, copies there those it lacks (named after their
# content, they never change).
set -eu

target="backups:${BACKUP_BUCKET}/backups"
name="$(date -u +%Y-%m-%dT%H%M%SZ).dump"

# Written whole first: a dump cut short must never look like a backup.
dump="$(mktemp)"
trap 'rm -f "$dump"' EXIT
pg_dump --format=custom --no-owner --file="$dump"
rclone copyto "$dump" "$target/database/$name"
rclone delete --min-age "${BACKUP_KEEP_DAYS:-30}d" "$target/database"
echo "backup $name sent to $target/database"

if [ "$RCLONE_CONFIG_BACKUPS_ENDPOINT" != "$RCLONE_CONFIG_IMAGES_ENDPOINT" ]; then
  # Before its first start, the site has not created its bucket yet.
  rclone mkdir "images:${BACKUP_IMAGES_BUCKET}"
  rclone copy --exclude "/backups/**" "images:${BACKUP_IMAGES_BUCKET}" "$target/images"
  echo "images copied to $target/images"
fi
