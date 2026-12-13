#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 scripts/schema.py --check
sh scripts/check-grammars.sh
cd site
pnpm astro check
pnpm build
diff -r public/schema dist/schema
