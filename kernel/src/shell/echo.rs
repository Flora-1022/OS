// FloraOS Kernel: Echo Command
// 
// Purpose: Text output utility for displaying user input
// Features: Space normalization, character filtering, line termination
// Input: Character array starting from position 5 (skip "echo ")
// 
// Developer: Hongye Fang
// License: MIT License

// Output text with normalized spacing
pub fn echo(b: &[char]) {
    let mut last_was_space = true;
    // Process characters starting after "echo " command
    for &ch in b.iter().skip(5) {
        if ch == '\0' {
            break;
        }
        // Handle multiple consecutive spaces
        if ch == ' ' {
            if !last_was_space {
                lib::print!(" ");
                last_was_space = true;
            }
        } else {
            lib::print!("{}", ch);
            last_was_space = false;
        }
    }
    lib::println!();
}