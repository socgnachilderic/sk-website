#!/usr/bin/env bash
# Renders the brand images served from public/: the link preview card in each
# language and the home screen icon. Needs Google Chrome; run it after
# changing share-card.html or touch-icon.html, then commit the images.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
public="$here/../public"
chrome="${CHROME:-google-chrome}"

render() { # <page> <width> <height> <output>
  "$chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 \
    --virtual-time-budget=3000 --window-size="$2,$3" --screenshot="$4" "file://$here/$1" 2>/dev/null
}

mkdir -p "$public/og"
for lang in fr en; do
  render "share-card.html#$lang" 1200 630 "$public/og/$lang.png"
done
render touch-icon.html 180 180 "$public/apple-touch-icon.png"
echo "brand images written to $public"
