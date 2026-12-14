#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$0")/.."

"${PYTHON:-python3}" - <<'PY'
import json
from pathlib import Path
import subprocess
import tomllib

license_id = "GPL-3.0-or-later"
workspace = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["workspace"]
if workspace["package"].get("license") != license_id or not Path("LICENSE").is_file():
    raise SystemExit(f"Expected {license_id} in Cargo.toml and a LICENSE file")

metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--no-deps", "--format-version", "1"]
))
packages = metadata["packages"]
if not packages:
    raise SystemExit("Expected at least one library in the workspace.")
for package in packages:
    if package["license"] != license_id:
        raise SystemExit(f"{package['name']} must use {license_id}")
registered = {Path(p["manifest_path"]).resolve() for p in packages}
manifests = {p.resolve() for p in Path("crates").glob("*/Cargo.toml")}
if registered != manifests:
    raise SystemExit(f"Unexpected or unregistered crates: {registered ^ manifests}")
for manifest in manifests:
    for name in ("README.md", "CHANGELOG.md"):
        path = manifest.parent / name
        if not path.is_file() or not path.read_text(encoding="utf-8").strip():
            raise SystemExit(f"Missing documentation: {path}")
PY

cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo test --workspace --doc --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo run --locked --quiet -p mgth-i18n --example greeting
