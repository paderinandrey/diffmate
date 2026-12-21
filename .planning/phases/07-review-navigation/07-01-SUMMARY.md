---
phase: 07-review-navigation
plan: 01
milestone: v1.2
completed: 2026-12-21
---

# Navigation in saved reviews

The [first v1.2 step](07-01-PLAN.md) adds a changed-file tree and keyboard navigation using only the patch and review threads stored with the draft. The [operator guide](../../../docs/install.md#interactive-review) lists shortcuts.

- The tree groups paths, including renames, mode-only changes and binary files. Counts cover inline findings and unresolved discussions in each subtree. The wide layout previews the selected file.
- Inline AI and open-thread shortcuts follow the rendered diff across files. Detached comments retain their labels. Cancelling file selection preserves the previous location.
- The tree captures publication and decision keys without changing review state. This step adds no GitHub calls or migrations.

## Local checks

- Both nextest runs passed 661 tests. Line coverage reached 91.58%. Nine live checks were skipped. The release build, lint, documentation links, dependency age and cargo-deny checks passed. Cargo-deny retained warnings for duplicate versions of fancy-regex and syn and the yanked pin-project-lite 0.2.17.
- In an isolated terminal session the release build showed a five-file draft at 124 and 68 columns. Folder counts survived folding. Thread navigation moved from price.rs to tax.rs and kept the selected comment in the paired layout.

The next v1.2 step is refreshing GitHub discussions independently of the agent. The current UI still shows the saved snapshot.
