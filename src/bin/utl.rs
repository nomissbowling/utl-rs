//! utl
//!
//! Cargo test with [-- --nocapture] or with [-- --show-output]
//!
//! - cargo test --bin utl --release -- --nocapture
//! - cargo test --bin utl --release -- --show-output
//! - cargo run --bin utl --release
//! - cargo build --bin utl --release
//!

use utl;

use std::{result::Result, error::Error};

/// main
pub fn main() -> Result<(), Box<dyn Error>> {
  Ok(())
}

/// utl test
pub fn utl_test() -> Result<(), Box<dyn Error>> {
  assert_eq!(utl::funcs_test()?, ()); // same as lib
  Ok(())
}

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use std::{result::Result, error::Error};
  use utl::core::*; // lib
  use crate::*; // main

  /// test utl
  #[test]
  fn test_utl() -> Result<(), Box<dyn Error>> {
    assert_eq!(funcs_test()?, ()); // same as lib
    assert_eq!(utl_test()?, ());
    Ok(())
  }
}
