// FloraOS Kernel: Color Management
// 
// Purpose: Terminal color demonstration and testing
// Features: 16x16 color matrix display, foreground/background combinations
// Output: Color codes in hex format with visual color blocks
// 
// Developer: Hongye Fang
// License: MIT License

use crate::syscalls::print::PRINTER;

// Display all possible VGA text mode color combinations
pub fn color() {
    // Iterate through all foreground colors
    for fg in 0..16 {
        // Iterate through all background colors
        for bg in 0..16 {
            unsafe {
                PRINTER.set_colors(fg, bg);
            }
            lib::print!(" {:X}{:X} ", fg, bg);
        }
        unsafe {
            PRINTER.reset_colors();
        }
        // Show foreground color code
        lib::print!("    0x0{:X}", fg);
        unsafe {
            PRINTER.reset_colors();
        }
        lib::print!("  ");
        // Show solid color block
        unsafe {
            PRINTER.set_colors(fg, fg);
        }
        lib::println!("    ");
    }
    // Reset to default colors
    unsafe {
        PRINTER.reset_colors();
    }
}