# Agent workflow

1. Read the README, roadmap, architecture or design notes and applicable specifications. Inspect nearby callers, tests and the working tree before editing.
2. Keep changes scoped. Preserve unrelated edits and existing tests. Explain any necessary test replacement in the review. Use small commits with one checkable purpose.
3. Implement actual behavior. Add a regression that fails for the defect. Run correctness checks before timing. Preserve language semantics at every optimization level.
4. Record commands, versions, failures and limitations. Keep checks enabled. Investigate failures and distinguish local verification from hosted CI.
5. Review new dependencies, versions, licenses, and the locked graph. Keep credentials, private data and machine-specific caches outside Git.
6. Record substantial design changes in a decision document. Update the roadmap and implementation status when a task finishes. Label future functionality explicitly.
7. Avoid destructive Git operations, history rewrites and force pushes. Work in a separate branch when integrating with an existing project. Inspect the staged diff before publishing.

Place new language syntax in the front end, target-specific instructions in the backend and host process management in the driver. Keep main.rs limited to process entry. Update ARCHITECTURE.md when a module boundary changes.
