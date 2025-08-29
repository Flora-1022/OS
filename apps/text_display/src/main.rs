/*
 * ========================================
 * FloraOS Application: Text Display
 * ========================================
 * Purpose:  Display various text patterns and ASCII art
 * Developer: AI Assistant
 * License:  MIT License
 * ========================================
 */

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use lib;
use lib::{print, println};

fn main() {
    println!("========================================");
    println!("         Text Display");
    println!("========================================");
    
    // Display welcome message
    display_welcome_message();
    
    // Display ASCII art
    display_ascii_art();
    
    // Display text patterns
    display_text_patterns();
    
    // Display system information
    display_system_info();
    
    println!("\n========================================");
    println!("Display completed!");
    println!("========================================");
}

fn display_welcome_message() {
    println!("\n🎉 Welcome to FloraOS Text Display!");
    println!("This is a simple text display application");
    println!("Demonstrating various text formats and patterns");
}

fn display_ascii_art() {
    println!("\n=== ASCII Art Display ===");
    
    // Simple tree pattern
    println!("    *");
    println!("   ***");
    println!("  *****");
    println!(" *******");
    println!("*********");
    println!("    |");
    println!("    |");
    
    // Smiley face
    println!("\n  :-)");
    println!(" /   \\");
    println!("|  o  |");
    println!(" \\___/");
    
    // Heart shape
    println!("\n  /\\___/\\");
    println!(" /       \\");
    println!("|  ❤️  ❤️  |");
    println!(" \\_______/");
}

fn display_text_patterns() {
    println!("\n=== Text Pattern Display ===");
    
    // Number pyramid
    println!("Number Pyramid:");
    for i in 1..=5 {
        for j in 1..=i {
            print!("{}", j);
        }
        println!();
    }
    
    // Letter pattern
    println!("\nLetter Pattern:");
    for i in 0..5 {
        for j in 0..5 {
            if i == j || i + j == 4 {
                print!("X");
            } else {
                print!("O");
            }
        }
        println!();
    }
    
    // Border pattern
    println!("\nBorder Pattern:");
    println!("┌─────────────────┐");
    println!("│                 │");
    println!("│    FloraOS      │");
    println!("│                 │");
    println!("└─────────────────┘");
}

fn display_system_info() {
    println!("\n=== System Information ===");
    println!("Operating System: FloraOS");
    println!("Architecture: x86_32");
    println!("Application Type: Text Display");
    println!("Developer: AI Assistant");
    println!("License: MIT");
    
    // Display some interesting numbers
    println!("\nInteresting Numbers:");
    println!("π ≈ 3.14159");
    println!("e ≈ 2.71828");
    println!("Golden Ratio ≈ 1.61803");
    
    // Display some mathematical sequences
    println!("\nMathematical Sequences:");
    println!("First 10 Fibonacci numbers:");
    let mut a = 0;
    let mut b = 1;
    for i in 0..10 {
        print!("{}", a);
        if i < 9 {
            print!(", ");
        }
        let temp = a + b;
        a = b;
        b = temp;
    }
    println!();
}

fn display_colored_text() {
    println!("\n=== Colored Text Simulation ===");
    println!("Note: In actual system, these texts would be displayed in different colors");
    println!("🔴 This is red text");
    println!("🟢 This is green text");
    println!("🔵 This is blue text");
    println!("🟡 This is yellow text");
    println!("🟣 This is purple text");
}

#[no_mangle]
#[link_section = ".start"]
pub extern "C" fn _start() {
    main();
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
