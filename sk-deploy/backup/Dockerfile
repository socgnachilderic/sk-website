# pg_dump and pg_restore of the same major version as the database, and
# rclone to reach the off-site storage.
FROM postgres:14-alpine
# rclone reads the remote from RCLONE_CONFIG_OFFSITE_* variables; an empty
# config file keeps it from warning about a missing one.
RUN apk add --no-cache rclone && touch /etc/rclone.conf
ENV RCLONE_CONFIG=/etc/rclone.conf
COPY schedule.sh backup.sh restore.sh /usr/local/bin/
CMD ["schedule.sh"]
