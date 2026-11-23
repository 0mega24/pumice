#!/bin/sh
# Records docs/evidence/<name>.tape with the psh of target/debug and puts the GIF and the text
# transcript on the `evidence` branch, which never merges, so recordings stay out of main.
# Usage, from the repo root after `make build`: docs/evidence/record.sh <name>
# The tape writes target/evidence/<name>.gif and target/evidence/<name>.txt.
set -eu
name=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p target/evidence
# vhs needs a monospace font that fontconfig finds; without one, letters spread out.
font=$(nix build --no-link --print-out-paths nixpkgs#jetbrains-mono)
printf '<?xml version="1.0"?><fontconfig><dir>%s/share/fonts</dir><include ignore_missing="yes">/etc/fonts/fonts.conf</include><cachedir>%s/cache</cachedir></fontconfig>\n' \
    "$font" "$work" > "$work/fonts.conf"
FONTCONFIG_FILE=$work/fonts.conf nix shell nixpkgs#vhs -c vhs "docs/evidence/$name.tape"
origin=$(git remote get-url origin)
git clone -q --depth 1 --branch evidence "$origin" "$work/branch"
cp "target/evidence/$name.gif" "target/evidence/$name.txt" "$work/branch/"
git -C "$work/branch" add "$name.gif" "$name.txt"
git -C "$work/branch" commit -qm "evidence: $name"
git -C "$work/branch" push -q origin evidence
repo=$(printf '%s\n' "$origin" | sed -E 's#^(git@github.com:|https://github.com/)##; s#\.git$##')
echo "![$name](https://github.com/$repo/blob/evidence/$name.gif?raw=true)"
echo "Transcript: https://github.com/$repo/blob/evidence/$name.txt"
