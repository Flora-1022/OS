/*
 * ========================================
 * FloraOS Build Script: Guess Number App
 * ========================================
 * Purpose:  Build configuration for Guess Number
 * Developer: AI Assistant
 * License:  MIT License
 * ========================================
 */

fn main() {
    let local_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-arg-bins=--script={}", local_path.join("linker.ld").display());
}
