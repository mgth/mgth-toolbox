# mgth-toolbox

Small, independent Rust libraries for application developers. Each crate has its
own dependencies, API documentation, examples and release history. Applications
can use one library without adopting a runtime or a UI framework.

Ce dépôt regroupe des bibliothèques Rust indépendantes. Chaque bibliothèque
propose ses propres exemples et sa documentation d’API.

## Libraries

| Crate | Purpose | Rust | Status |
|---|---|---|---|
| [mgth-i18n](crates/mgth-i18n/README.md) | JSON catalogs, locale matching and named arguments | 1.94+ | Unreleased |

Run the [greeting example](crates/mgth-i18n/examples/greeting.rs) with
`cargo run --locked -p mgth-i18n --example greeting`. See the
[roadmap](docs/roadmap.md) for other proposed libraries.

## Development

Use stable Rust with Cargo, rustfmt and Clippy, plus Python 3.11 or later.
From the repository root, run

```sh
bash scripts/check.sh
```

The checks cover workspace membership, license metadata, formatting, lints,
tests, doctests, documentation and the example. CI runs on Linux, Windows
and macOS with stable Rust, plus Rust 1.94.0 on Linux.
See the [contribution guide](CONTRIBUTING.md) for the layout and
the [library documentation template](docs/library-template.md) for the
information each crate should provide.

## Licensing

mgth-toolbox and its crates are licensed under the [GNU General Public License](LICENSE),
either version 3 or, at your option, any later version published by the Free
Software Foundation (`GPL-3.0-or-later`).
