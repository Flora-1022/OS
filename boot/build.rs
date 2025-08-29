/*
 * ========================================
 * FloraOS Boot Build Script
 * ========================================
 * Purpose:  Boot compilation setup
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

fn main() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let linker_script = std::path::Path::new(manifest_dir).join("linker.ld");
    
    // Debug output to see what paths we're working with
    println!("cargo:warning=Manifest dir: {}", manifest_dir);
    println!("cargo:warning=Linker script path: {}", linker_script.display());
    
    // Verify the linker script exists
    if !linker_script.exists() {
        panic!("Linker script not found at: {}", linker_script.display());
    }
    
    println!("cargo:rustc-link-arg-bins=--script={}", linker_script.display());
}