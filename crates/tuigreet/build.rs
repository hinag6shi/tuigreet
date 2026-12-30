use std::env;

fn main() {
  println!("cargo:rustc-env=VERSION={}", env!("CARGO_PKG_VERSION"));
  println!("cargo:rustc-env=TARGET={}", env::var("TARGET").unwrap());
}
