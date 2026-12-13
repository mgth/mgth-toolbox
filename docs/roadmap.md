# Library roadmap

These are candidate libraries. Names and interfaces may change during review.

## 1. Message catalogs

Start with `mgth-i18n`. The first milestone is a small, UI-independent catalog
reader with explicit locale selection, fallback and named arguments.

Consider a catalog with the message `{name} — {count}`. If the caller passes
`name = "Track {count}"` and `count = 2`, the result should be
`Track {count} — 2`. Values are data and are never expanded a second time.

The first version should include a runnable example with two languages and
tests for missing keys, mismatched placeholders, literal braces and independent
catalogs in the same process. Applications choose their locale policy and own
their messages.

## 2. File replacement

Explore `mgth-fs` around writing to a sibling temporary file and replacing the
destination. Cover both byte slices and streamed output. Document the visibility
of a replacement separately from durability after a power loss.

Before a release, exercise failed writes, failed replacements, cleanup, existing
permissions, symbolic links and competing writers on each supported platform.
Expose the precise guarantees of each supported operation.

## 3. Allocation measurements

Compare existing test libraries with the need to count allocations, bytes and
reallocations on one thread. Add a helper only if a documented gap remains.
The test binary chooses the global allocator.

## Release criteria

Each library needs a focused API, a license and provenance review, a compiling
quick start, documented limitations and passing checks. Version libraries
independently. Use tags of the form `<crate>-v<version>` and describe changes
in the corresponding crate’s changelog. Registry publication is a separate
decision.
