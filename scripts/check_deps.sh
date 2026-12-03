#!/usr/bin/env bash
# Fails if a forbidden crate is in the dependency tree (stack rules).
set -euo pipefail
bad=0
for c in axum egui eframe tantivy leptos yew; do
  if cargo tree --workspace --prefix none 2>/dev/null | grep -q "^$c v"; then echo "FORBIDDEN crate in tree: $c"; bad=1; fi
done
if grep -rn --include=Cargo.toml -E '^(sqlx|tokio|reqwest|hyper)' shared/Cargo.toml; then echo "shared must not use implementation crates"; bad=1; fi
exit $bad
