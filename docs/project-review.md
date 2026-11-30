# Working name and licensing decision

Swarf is provisional. An existing repository utility ships the identical swarf command ([project](https://github.com/mschulkind-oss/swarf)). A CNC feeds and speeds calculator also uses the exact name ([project](https://github.com/TinyWorkshopDesign/swarf)). This creates command discovery and engineering-market overlap. Use explicit compiler paths. Owner decision pending before package registration or general distribution.

The Rust workspace has no third-party crates. The build invokes a separately installed LLVM/Clang and platform toolchain. Generated scalar objects contain no bundled Swarf runtime. Check notices again before shipping any toolchain binaries.

MIT is short and requires preservation of notices. Apache-2.0 includes an express patent license, termination provisions and notice obligations. Offering MIT OR Apache-2.0 gives downstream developers a choice and requires maintaining both texts. Recommend the dual option for compiler code, subject to owner approval. Keep brand permission separate. No license grant has been selected for the new repositories.

Gramix sources remain AGPL-3.0-only. Compiling a separate source file does not itself transfer the compiler's license to the output. A linked Gramix module distributed with the application must permit distribution of the combined work under Gramix's terms. Preserve any applicable notices, provide corresponding source and build instructions, and review network-use obligations when applicable. Write integration-specific kernels inside Gramix under its existing terms. Recheck if the compiler starts linking runtime code.

References: [GNU licensing FAQ](https://www.gnu.org/licenses/gpl-faq.html), [Apache license](https://www.apache.org/licenses/LICENSE-2.0), [MIT text](https://opensource.org/license/mit), [Gramix policy](https://github.com/lovlyDev/Gramix/blob/main/docs/LICENSING.md).
