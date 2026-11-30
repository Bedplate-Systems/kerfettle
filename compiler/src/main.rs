mod driver;
use std::process;
fn main() {
    match driver::run() {
        Ok(code) => process::exit(code),
        Err(e) => {
            eprintln!("kerfettle: {e}");
            process::exit(1)
        }
    }
}
