# Name and licensing

Kerfettle combines *kerf* (a cut) and *fettle* (to finish or adjust a workpiece). The command is `kerfettle` and source files use `.kft`. On 1 December 2026 the exact-name web search and GitHub repository-name search returned no matches before the rename. Exact package lookups on crates.io, npm and PyPI returned HTTP 404. These checks cover public software discoverability only. The original working name Swarf shared a command with an [existing utility](https://github.com/mschulkind-oss/swarf).

GitHub Linguist lists .sw under Sway. Its language database does not currently list .kft; this prevents the old extension collision. A dedicated language label and highlighting require upstream support. [Linguist database](https://github.com/github-linguist/linguist/blob/main/lib/linguist/languages.yml)

Bedplate publishes this compiler and its benchmark suite under [Apache-2.0](../LICENSE). The compiler has no third-party Rust crates. Users supply Clang and their host toolchain separately. Scalar objects contain no bundled Kerfettle runtime. The optional module in Gramix follows that project's [AGPL-3.0-only licensing](https://github.com/lovlyDev/Gramix/blob/main/docs/LICENSING.md).
