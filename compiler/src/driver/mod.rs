mod native;
mod temp;
use self::{native::build, temp::Temp};
use kerfettle::Result;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};
const USAGE:&str="kerfettle --version | check FILE | emit-ir FILE | build FILE [-o OUTPUT] [--object] | run FILE | test FILE...";
pub(crate) fn run() -> Result<i32> {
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
            let ir = kerfettle::compile(&src)?.ir;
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
