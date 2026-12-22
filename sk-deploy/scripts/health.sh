#!/usr/bin/env bash
# Whether the site answers, asked from the server itself.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

address="$(docker compose port web 8080)"
curl --fail --silent --show-error --max-time 5 --output /dev/null "http://${address}/robots.txt"
echo "The site answers on http://${address}"
