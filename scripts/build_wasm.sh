#!/usr/bin/env bash
# Builds both Iced bundles for the browser and writes the generated loader pages.
#   public bundle -> $OUT/public  (served at /)
#   app bundle    -> $OUT/app     (served at /app/ only with a session)
# Needs: the wasm32-unknown-unknown target of the SAME rustc version, and wasm-bindgen-cli matching Cargo.lock.
# Needs: wasm-opt (binaryen), e.g. `npm install -g binaryen`. Set SKIP_WASM_OPT=1 to build without it (slower code).
# Optional: brotli.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="${1:-dist}"
if [ -z "${SKIP_WASM_OPT:-}" ] && ! command -v wasm-opt >/dev/null; then
  echo "ERROR: wasm-opt (binaryen) is not installed. Install it (npm install -g binaryen) or set SKIP_WASM_OPT=1." >&2
  exit 1
fi
rm -rf "$OUT"; mkdir -p "$OUT/public" "$OUT/app"
cargo build --release -p frontend --target wasm32-unknown-unknown
T="${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release"
for pair in "reachai-public:public:/" "reachai-app:app:/app/"; do
  IFS=: read -r bin dir base <<< "$pair"
  wasm-bindgen --target web --no-typescript --out-dir "$OUT/$dir" --out-name "$bin" "$T/$bin.wasm"
  before=$(wc -c < "$OUT/$dir/${bin}_bg.wasm")
  if [ -z "${SKIP_WASM_OPT:-}" ]; then
    wasm-opt -O3 -o "$OUT/$dir/${bin}_bg.wasm" "$OUT/$dir/${bin}_bg.wasm"
    echo "$bin: wasm-opt -O3: $before -> $(wc -c < "$OUT/$dir/${bin}_bg.wasm") bytes"
  else
    echo "$bin: $before bytes (wasm-opt skipped)"
  fi
  version=$(sha256sum "$OUT/$dir/${bin}_bg.wasm" | cut -c1-16)
  # Generated loader (no inline script, so the content security policy stays strict).
  printf "import init from './%s.js?v=%s';\ninit(new URL('./%s_bg.wasm?v=%s', import.meta.url));\n" "$bin" "$version" "$bin" "$version" > "$OUT/$dir/loader.js"
  cat > "$OUT/$dir/index.html" <<HTML
<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>ReachAI</title><link rel="stylesheet" href="${base}loader.css"></head>
<body><noscript>ReachAI needs JavaScript and WebAssembly to run.</noscript><div id="boot">Loading ReachAI…</div>
<script type="module" src="${base}loader.js"></script></body></html>
HTML
  printf "html,body{margin:0;height:100%%;background:#010101;color:#e2e6e8;font-family:sans-serif}canvas{position:fixed;top:0;left:0;display:block;width:100%%;height:100%%}#boot{padding:24px}\n" > "$OUT/$dir/loader.css"
  if command -v brotli >/dev/null; then brotli -f -k "$OUT/$dir/${bin}_bg.wasm" "$OUT/$dir/$bin.js"; fi
done
# The public bundle also answers /privacy, /terms and /cookies.
for p in privacy terms cookies; do mkdir -p "$OUT/public/$p"; cp "$OUT/public/index.html" "$OUT/public/$p/index.html"; done
ls -l "$OUT/public" "$OUT/app"
