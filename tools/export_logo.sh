#!/usr/bin/env bash
# PNG icons for the web page and the README's banner from the drawings of make_logo.py.
# Needs Inkscape, ImageMagick and the font Red Hat Display.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 tools/make_logo.py
mkdir -p app/public
png() { inkscape "$1" -w "$2" -o "$3" 2>/dev/null; }
png branding/icon.svg 512 branding/icon-512.png
png branding/icon.svg 180 app/public/apple-touch-icon.png
banner=$(mktemp --suffix=.png)
trap 'rm -f "$banner"' EXIT
png branding/banner.svg 2304 "$banner"
magick "$banner" -quality 90 branding/banner.jpg
# The picture shown when a link to the page is shared.
magick "$banner" -resize 1200x -quality 85 app/public/preview.jpg
