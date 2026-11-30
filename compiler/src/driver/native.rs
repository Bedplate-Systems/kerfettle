use super::temp::Temp;
use kerfettle::Result;
use std::{env, fs, path::Path, process::Command};
fn clang(args: &[&Path]) -> Result<()> {
    let cmd = env::var_os("KERFETTLE_CLANG").unwrap_or_else(|| "clang".into());
    let status = Command::new(&cmd)
        .args(args)
        .status()
        .map_err(|e| format!("{cmd:?}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Clang exited with {status}"))
    }
}
pub(super) fn build(source: &Path, out: &Path, object: bool) -> Result<()> {
    let module = kerfettle::compile(&fs::read_to_string(source).map_err(|e| e.to_string())?)?;
    if !object && !module.has_main {
        return Err("executable needs main".into());
    }
    let tmp = Temp::new()?;
    let ll = tmp.0.join("module.ll");
    let obj = tmp.0.join("module.o");
    fs::write(&ll, module.ir).map_err(|e| e.to_string())?;
    clang(&[
        Path::new("-Wno-override-module"),
        Path::new("-O2"),
        Path::new("-c"),
        &ll,
        Path::new("-o"),
        if object { out } else { &obj },
    ])?;
    if !object {
        clang(&[&obj, Path::new("-o"), out])?
    }
    Ok(())
}
