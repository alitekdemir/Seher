#!/bin/bash
# Seher.app paketini ve onu taşıyan DMG dosyasını hazırlar. Yalnız macOS'ta çalışır.
# Kullanım: kurulum/mac/paketle.sh <Seher programı> <sürüm> <çıkacak.dmg>
set -euo pipefail
program=$1 surum=$2 cikti=$3
burada=$(cd "$(dirname "$0")" && pwd)
gecici=$(mktemp -d)
trap 'rm -rf "$gecici"' EXIT
app="$gecici/dmg/Seher.app"

mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$program" "$app/Contents/MacOS/Seher"
chmod 755 "$app/Contents/MacOS/Seher"
cp "$burada/Seher.icns" "$app/Contents/Resources/"
sed "s/SURUM/$surum/" "$burada/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

# Apple kimliği yok; bu imza yalnız paketin bütünlüğünü gösterir. Apple işlemcili Mac'ler bunsuz açmaz.
codesign --force --sign - "$app"
codesign --verify --strict "$app"

ln -s /Applications "$gecici/dmg/Applications"
cp "$burada/Önce beni oku.txt" "$gecici/dmg/"
rm -f "$cikti"
# hdiutil arada bir "Resource busy" der; birkaç kez denenir.
for i in 1 2 3 4 5; do
    hdiutil create -volname Seher -srcfolder "$gecici/dmg" -fs HFS+ -format UDZO -ov "$cikti" && break
    [ "$i" -lt 5 ] || exit 1
    sleep 3
done
