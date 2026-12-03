# 0006 Iced WASM build

Status: accepted (replaces "WASM unverified")

The frontend is written in Iced and built for the browser with `scripts/build_wasm.sh`. The wasm32 target is not available through rustup in every environment. It was built here with a Rust toolchain that includes the wasm32 standard library and `wasm-bindgen-cli` that matches `Cargo.lock`. The result was run in headless Chrome. See `docs/honest-status.md` for what was and was not looked at.
