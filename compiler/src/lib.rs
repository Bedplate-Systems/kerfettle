mod frontend;
mod llvm;
mod sema;
mod types;

pub type Result<T> = std::result::Result<T, String>;

pub struct CompiledModule {
    pub ir: String,
    pub has_main: bool,
}

/// Parse and check a single source module, then emit host-independent LLVM IR.
pub fn compile(source: &str) -> Result<CompiledModule> {
    let module = frontend::parser::parse(source)?;
    let signatures = sema::signatures(&module)?;
    let ir = llvm::emit(&module, &signatures)?;
    Ok(CompiledModule {
        ir,
        has_main: signatures.contains_key("main"),
    })
}
