#!/bin/bash
# DMG'yi açar, Seher'i kurup çalıştırır, beklenen durumda mı diye bakar. Yalnız macOS'ta, GitHub makinesi için.
# Kullanım: kurulum/mac/dene.sh <Seher.dmg> [ekran görüntülerinin klasörü]
set -euo pipefail
dmg=$1 resim=${2:-}
bag=$(mktemp -d)
ayar="$HOME/Library/Application Support/Seher"
[ ! -e /Applications/Seher.app ] || { echo "Seher zaten kurulu; deneme onun üstüne yazmaz"; exit 1; }
son() {
    pkill -x Seher || true
    hdiutil detach "$bag" -quiet || true
    [ ! -f "$ayar/seher.log" ] || cat "$ayar/seher.log"
}
trap son EXIT
goruntu() { [ -z "$resim" ] || screencapture -x "$resim/$1.png" || true; }

hdiutil attach "$dmg" -mountpoint "$bag" -nobrowse -quiet
cp -R "$bag/Seher.app" /Applications/
open /Applications/Seher.app
sleep 8
goruntu 1-ilk-acilis
pgrep -x Seher
# Ayarlar paketin içine değil, kullanıcının klasörüne yazılmalı; paketin imzası bozulmamalı.
[ -f "$ayar/seher.log" ]
[ ! -e /Applications/Seher.app/Contents/MacOS/seher.log ]
codesign --verify --strict /Applications/Seher.app
# Dock'ta görünmeyen uygulama türü.
lsappinfo info -only ApplicationType Seher | tee /dev/stderr | grep -q UIElement
# İkinci kez açılınca ikinci kopya çalışmaz.
open /Applications/Seher.app
sleep 3
goruntu 2-yeniden-acilis
[ "$(pgrep -x Seher | wc -l)" -eq 1 ]
/Applications/Seher.app/Contents/MacOS/Seher --kapat
sleep 2
if pgrep -x Seher; then echo "Seher kapanmadı"; exit 1; fi
echo "Mac denemesi geçti"
