# Contributing

## Add a library

1. Describe the behavior with a small example and a failing regression test.
   Check whether an existing library already meets the need.
2. Run `cargo new --lib --vcs none crates/<name>`. Verify that Cargo lists
   `crates/<name>` in the root workspace members.
3. Inherit the workspace edition, repository, publication policy and
   [license](LICENSE). Set `license.workspace = true` in the crate's
   `[package]` section. Use `// SPDX-License-Identifier: GPL-3.0-or-later`
   for new Rust source files. Review the origin and license of reused material
   and preserve its notices. Choose a package version and document the
   minimum Rust version.
4. Write the [crate README](docs/library-template.md), a changelog and a
   runnable example. Include the README in the crate root with
   `#![doc = include_str!("../README.md")]` to test Rust examples as doctests.
5. Link the crate from the root README, run `cargo generate-lockfile` for the
   first package, and commit the workspace lockfile. On later changes keep
   dependency updates focused.
6. Run `bash scripts/check.sh`. Describe behavior changes, error cases and
   platform coverage in the pull request.

## Documentation

Use self-contained examples with synthetic inputs. Public documentation must
work from a clean checkout. Keep deployment settings, downstream inventories,
private links, local paths and project-specific migration plans out of this
repository, including its issues, pull requests and CI output.

Explain the contract in rustdoc and link to it from the README. Keep each
library's dependencies and feature flags local unless more than one crate
needs them. Document optional features and test their supported combinations.
