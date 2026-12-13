#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

count=$(python3 - <<'PY'
import json
from pathlib import Path
import subprocess

metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--no-deps", "--format-version", "1"]
))
packages = metadata["packages"]
registered = {Path(p["manifest_path"]).resolve() for p in packages}
manifests = {p.resolve() for p in Path("crates").glob("*/Cargo.toml")}
if registered != manifests:
    raise SystemExit(f"Unexpected or unregistered crates: {registered ^ manifests}")
for manifest in manifests:
    for name in ("README.md", "CHANGELOG.md"):
        path = manifest.parent / name
        if not path.is_file() or not path.read_text().strip():
            raise SystemExit(f"Missing documentation: {path}")
print(len(packages))
PY
)
if [[ "$count" == 0 ]]; then
    echo "Workspace validated. No crates to build yet."
    exit 0
fi

cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo test --workspace --doc --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
