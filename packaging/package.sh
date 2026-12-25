#!/usr/bin/env bash
# Turns release builds into a download in dist/. Run by the build workflow.
# Usage: packaging/package.sh windows-x64|macos|linux-x64
set -euo pipefail
cd "$(dirname "$0")/.."

binary=alcohol-recovery-tracker
title="Alcohol Recovery Tracker"
file="$PWD/dist/Alcohol-Recovery-Tracker-$1"
work=$(mktemp -d)
mkdir -p dist

copy_licences() {
  cp THIRD-PARTY-LICENSES.txt "$1/"
  cp assets/fonts/OFL.txt "$1/FONT-LICENSE.txt"
}

case "$1" in
  windows-x64)
    exe="target/x86_64-pc-windows-msvc/release/$binary.exe"
    if grep -aqi "vcruntime140" "$exe"; then
      echo "The app would need a separate Visual C++ download" >&2
      exit 1
    fi
    mkdir "$work/$title"
    cp "$exe" "$work/$title/$title.exe"
    copy_licences "$work/$title"
    (cd "$work" && 7z a -tzip "$(cygpath -w "$file.zip")" "$title")
    ;;
  macos)
    app="$work/$title.app"
    mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
    lipo -create -output "$app/Contents/MacOS/$binary" \
      "target/aarch64-apple-darwin/release/$binary" \
      "target/x86_64-apple-darwin/release/$binary"
    lipo "$app/Contents/MacOS/$binary" -verify_arch arm64 x86_64
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
    sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
    plutil -lint "$app/Contents/Info.plist"
    copy_licences "$app/Contents/Resources"
    # Apple chips only run signed code. This free signature names no developer.
    codesign --force --sign - "$app"
    ditto -c -k --keepParent "$app" "$file.zip"
    ;;
  linux-x64)
    mkdir "$work/$binary"
    install -m 755 "target/x86_64-unknown-linux-gnu/release/$binary" "$work/$binary/"
    copy_licences "$work/$binary"
    tar -C "$work" --owner=0 --group=0 -czf "$file.tar.gz" "$binary"
    ;;
  *)
    echo "Unknown package: $1" >&2
    exit 2
    ;;
esac
rm -rf "$work"
ls -l dist
