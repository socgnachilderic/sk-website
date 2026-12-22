#!/bin/sh
# Runs backup.sh every day at 02:30 UTC. crond starts its jobs with an empty
# environment, so the settings are saved for them first.
set -eu

export -p | grep -E "^export (PG|RCLONE_|BACKUP_)" > /run/backup.env
echo "30 2 * * * . /run/backup.env && /usr/local/bin/backup.sh" | crontab -
exec crond -f -l 8
