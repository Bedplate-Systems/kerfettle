mod lower;
mod syntax;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{self, Command},
    time::{SystemTime, UNIX_EPOCH},
};
use syntax::Result;
struct Temp(PathBuf);
impl Temp {
    fn new() -> Result<Self> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let p = env::temp_dir().join(format!("kerfettle-{}-{stamp}", process::id()));
        fs::create_dir(&p).map_err(|e| e.to_string())?;
        Ok(Self(p))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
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
fn build(source: &Path, out: &Path, object: bool) -> Result<()> {
    let functions = syntax::parse(&fs::read_to_string(source).map_err(|e| e.to_string())?)?;
    let ir = lower::module(&functions)?;
    if !object && !functions.iter().any(|f| f.name == "main") {
        return Err("executable needs main".into());
    }
    let tmp = Temp::new()?;
    let ll = tmp.0.join("module.ll");
    let obj = tmp.0.join("module.o");
    fs::write(&ll, ir).map_err(|e| e.to_string())?;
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
const USAGE:&str="kerfettle --version | check FILE | emit-ir FILE | build FILE [-o OUTPUT] [--object] | run FILE | test FILE...";
fn run() -> Result<i32> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args == ["--version"] {
        println!("kerfettle {}", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    if args == ["--help"] {
        println!("{USAGE}");
        return Ok(0);
    }
    if args.len() < 2 {
        return Err(USAGE.into());
    }
    let file = Path::new(&args[1]);
    match args[0].as_str() {
        "check" | "emit-ir" if args.len() == 2 => {
            let src = fs::read_to_string(file).map_err(|e| e.to_string())?;
            let ir = lower::module(&syntax::parse(&src)?)?;
            if args[0] == "emit-ir" {
                print!("{ir}")
            }
        }
        "build" => {
            let mut object = false;
            let mut output = None;
            let mut rest = args[2..].iter();
            while let Some(opt) = rest.next() {
                match opt.as_str() {
                    "--object" => object = true,
                    "-o" => output = Some(PathBuf::from(rest.next().ok_or(USAGE)?)),
                    _ => return Err(USAGE.into()),
                }
            }
            let out = output.unwrap_or_else(|| {
                file.with_extension(if object {
                    "o"
                } else {
                    env::consts::EXE_EXTENSION
                })
            });
            if out == file
                || fs::canonicalize(file)
                    .ok()
                    .zip(fs::canonicalize(&out).ok())
                    .is_some_and(|(a, b)| a == b)
            {
                return Err("output aliases input".into());
            }
            build(file, &out, object)?
        }
        "test" | "run" if args[0] == "test" || args.len() == 2 => {
            let tmp = Temp::new()?;
            let exe = tmp.0.join(format!("test{}", env::consts::EXE_SUFFIX));
            for f in &args[1..] {
                build(Path::new(f), &exe, false).map_err(|e| format!("{f}: {e}"))?;
                let status = Command::new(&exe)
                    .status()
                    .map_err(|e: io::Error| e.to_string())?;
                if args[0] == "run" {
                    return Ok(status.code().unwrap_or(1));
                }
                if !status.success() {
                    return Err(format!("{f}: {status}"));
                }
                println!("PASS {f}")
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(0)
}
fn main() {
    match run() {
        Ok(code) => process::exit(code),
        Err(e) => {
            eprintln!("kerfettle: {e}");
            process::exit(1)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn compile(s: &str) -> Result<String> {
        lower::module(&syntax::parse(s)?)
    }
    #[test]
    fn rejects_invalid_programs() {
        for (body, reason) in [
            ("let x = 1; x = 2; return x;", "immutable"),
            ("return false;", "expected Int"),
            ("if true { let x = 1; } return x;", "unknown variable"),
            ("while 1 {} return 0;", "expected Bool"),
            ("return 1; return 2;", "unreachable"),
            ("var x = 0;", "missing return"),
            ("return missing();", "unknown function"),
            ("return 2147483648;", "out of range"),
            ("return 1 + ;", "expected identifier"),
            ("let a = [true]; return 0;", "expected Int"),
            ("let a = [1]; a[0] = 2; return 0;", "immutable"),
            ("let a = [1]; return a[false];", "expected Int"),
            ("var a = [1]; a = [2,3]; return 0;", "expected Array"),
            ("return 3 == [3];", "expected Array"),
            ("return 3 / 2;", "division requires f64"),
            ("let n = 1; return n.len;", "len requires a local array"),
            ("let n = 2.0 + 3; return 0;", "expected Int"),
            ("let n = 2.; return 0;", "expected digit"),
        ] {
            assert!(
                compile(&format!("fn main() -> i32 {{ {body} }}"))
                    .unwrap_err()
                    .contains(reason),
                "{body}"
            );
        }
    }
    #[test]
    fn accepts_forward_calls() {
        assert!(compile("fn main()->i32{return f(3);} fn f(a:i32)->i32{return a*2;}").is_ok())
    }
    #[test]
    fn lexer_handles_unicode_comments() {
        assert!(compile("// 安全\nfn main()->i32{return 0;}").is_ok());
        assert!(compile("π").is_err())
    }
}
