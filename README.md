# mgth-toolbox

Small, independent Rust libraries for application developers. Each crate has its
own dependencies, API documentation, examples and release history. Applications
can use one library without adopting a runtime or a UI framework.

Ce dépôt regroupera des bibliothèques Rust indépendantes. Chaque bibliothèque
aura ses propres exemples et sa documentation d’API.

## Status

The workspace is ready for its first library. No packages or releases are
available yet. The [roadmap](docs/roadmap.md) describes the proposed scope.

## Development

Use stable Rust with Cargo, rustfmt and Clippy, plus Python 3.11 or later.
From the repository root, run

```sh
bash scripts/check.sh
```

The check validates workspace membership even before the first crate is added.
Once a package exists, it also checks formatting, lints, tests, doctests and
documentation. See the [contribution guide](CONTRIBUTING.md) for the layout and
the [library documentation template](docs/library-template.md) for the
information each crate should provide.

## Licensing

mgth-toolbox and its crates are licensed under the [GNU General Public License](LICENSE),
either version 3 or, at your option, any later version published by the Free
Software Foundation (`GPL-3.0-or-later`).
