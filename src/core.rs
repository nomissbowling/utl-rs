//! core
//!

use std::path::{Path, PathBuf};
use std::{result::Result, error::Error, env::VarError};

use mime_guess;
// use asciiz::u8z::U8zBuf; // use in macro

/// macro i8zp! unsafe
#[macro_export]
macro_rules! i8zp {
  ($s: expr) => { asciiz::u8z::U8zBuf::from_u8array($s.as_bytes()).as_i8p() };
}
// pub use i8zp

/// guess_type
pub fn guess_type(src: &str) -> String {
  // check only extension (take the first of output candidate list)
  mime_guess::from_path(Path::new(src)).first_or_octet_stream().as_ref().into()
  // or mime_infer (not fetch file)
  // otherwise crate infer or tree_magic_mini (both always fetch file)
  // or (.tcl) package require fileutil::magic::filetype (always fetch file)
}

/// splitext
pub fn splitext(src: &str) -> String {
  let p = PathBuf::from(src); // .extension via Option<&OsStr> via Option<&str>
  let ext = p.extension().map_or("", |osstr| osstr.to_str().map_or("", |e| e));
  format!("{}{}", if ext.len() > 0 { "." } else { "" }, ext)
}

/// env_or
pub fn env_or<F>(k: &str, mut recover: F) -> String
  where F: FnMut(VarError) -> String {
  std::env::var(k).map_or_else(|err| { recover(err) }, |s| s)
}

/// funcs_test
pub fn funcs_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(guess_type("dummy/fname.png"), "image/png");
  assert_eq!(guess_type("fname.png"), "image/png");
  assert_eq!(guess_type("dummy/fname"), "application/octet-stream");
  assert_eq!(guess_type("fname"), "application/octet-stream");
  assert_eq!(splitext("dummy/fname.ext"), ".ext");
  assert_eq!(splitext("fname.ext"), ".ext");
  assert_eq!(splitext("dummy/fname"), "");
  assert_eq!(splitext("fname"), "");
  assert_eq!(env_or("NOT_EXIST_ENV", |_err| { "none".into() }), "none");
  Ok(())
}

/// lib_test
pub fn lib_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(funcs_test()?, ());
  Ok(())
}
