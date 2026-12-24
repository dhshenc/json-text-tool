#!/bin/sh
set -eu
cargo bundle --release
app='target/release/bundle/osx/JSON Text Tool.app'
plutil -replace CFBundleDocumentTypes -json '[{"CFBundleTypeName":"JSON","CFBundleTypeRole":"Editor","LSHandlerRank":"Alternate","LSItemContentTypes":["public.json"],"CFBundleTypeExtensions":["json"]}]' "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
