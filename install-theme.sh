#!/bin/sh
# Copies an OpenCore theme to the USB's EFI partition, where canopy.rs reads it.
# Usage:  sh install-theme.sh <OpenCore Resources folder> [USB EFI mount] [theme]
#   Resources folder  the one holding Image/ and Font/ (OcBinaryData/Resources)
#   USB EFI mount     default "/Volumes/EFI 1"
#   theme             default Acidanthera/GoldenGate (the folder under Image/)
set -e
RES="$1"
EFI="${2:-/Volumes/EFI 1}"
THEME="${3:-Acidanthera/GoldenGate}"

[ -d "$RES/Image/$THEME" ] || { echo "ERROR: no $RES/Image/$THEME"; exit 1; }
ls "$RES"/Font/Font_*x.png >/dev/null 2>&1 || { echo "ERROR: no Font_1x.png in $RES/Font"; exit 1; }
[ -d "$EFI/EFI/stela" ] || { echo "ERROR: $EFI/EFI/stela not found: pass the USB's EFI mount as the 2nd argument"; exit 1; }

DEST="$EFI/EFI/stela/Resources"
mkdir -p "$DEST/Image/$THEME" "$DEST/Font"
cp -R "$RES/Image/$THEME/." "$DEST/Image/$THEME/"
cp "$RES"/Font/Font_*x.* "$DEST/Font/"
printf 'root=\\EFI\\stela\\Resources\ntheme=%s\n' "$THEME" > "$EFI/EFI/stela/canopy.cfg"

echo "OK: theme $THEME copied to $DEST"
du -sh "$DEST" | cut -f1 | sed 's/^/size: /'
