#!/usr/bin/env bash
# Fetch GeoNames' gazetteer (https://www.geonames.org, CC BY 4.0) into
# data/ (git-ignored), then import it:
#   sk-cli import-cities --cities apps/cli/geonames/data/cities5000.txt \
#       --regions apps/cli/geonames/data/admin1CodesASCII.txt
# GeoNames rebuilds its dumps every day, so they are not pinned to a hash:
# they come over HTTPS from its own server. About 6 MB.
#   cities5000.zip        the cities of 5,000 people or more
#   admin1CodesASCII.txt  the names of their first-level divisions
set -euo pipefail

data="$(cd "$(dirname "$0")" && pwd)/data"
mkdir -p "$data"
origin=https://download.geonames.org/export/dump

download() {
    curl --fail --silent --show-error --location --output "$2" "$1"
}

download "$origin/cities5000.zip" "$data/cities5000.zip"
download "$origin/admin1CodesASCII.txt" "$data/admin1CodesASCII.txt"
unzip -o -q "$data/cities5000.zip" cities5000.txt -d "$data"
rm "$data/cities5000.zip"
echo "$(wc -l < "$data/cities5000.txt") cities in $data/cities5000.txt"
