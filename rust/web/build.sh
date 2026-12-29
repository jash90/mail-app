#!/bin/sh
# Builds the app for the browser into the folder site/ of the target folder
# (CARGO_TARGET_DIR, or target/web):
#   web/build.sh && python3 web/serve.py
# Needs once:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.129 --locked
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target/web}"
site="$CARGO_TARGET_DIR/site"

# The tool and the crate have to be the same version.
pinned="$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' crates/mail-app/Cargo.toml)"
if [ "$(wasm-bindgen --version)" != "wasm-bindgen $pinned" ]; then
  echo "cargo install wasm-bindgen-cli --version $pinned --locked" >&2
  exit 1
fi

cargo rustc --locked -p mail-app --lib --crate-type cdylib --profile web --target wasm32-unknown-unknown

rm -rf "$site"
mkdir -p "$site/new"
wasm-bindgen --target web --no-typescript --out-name mail --out-dir "$site/new" \
  "$CARGO_TARGET_DIR/wasm32-unknown-unknown/web/mail_app.wasm"
cp web/app.js "$site/new/"

# The files of a build stand in a folder named after what is in them.
id="$(cat web/index.html web/sw.js "$site"/new/* | shasum -a 256 | cut -c 1-16)"
mv "$site/new" "$site/$id"
for file in index.html sw.js; do
  sed "s/BUILD_ID/$id/g" "web/$file" > "$site/$file"
done
