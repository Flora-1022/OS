/*
 * ========================================
 * FloraOS Bootloader Build Script
 * ========================================
 * Purpose:  Bootloader compilation setup
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

/// 构建脚本主函数
/// 
/// 在编译时执行，配置链接器参数
fn main() {
    // 获取当前包的根目录路径
    let local_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    
    // 设置链接器脚本路径
    // 这告诉rustc使用我们自定义的链接器脚本来控制内存布局
    println!(
        "cargo:rustc-link-arg-bins=--script={}", 
        local_path.join("linker.ld").display()
    );
}