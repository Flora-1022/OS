// FloraOS Command Shell Implementation
// 
// This module provides a comprehensive command-line interface for the operating system.
// It handles user input, command parsing, and execution of various system commands.
// 
// Features:
// - Interactive command input with cursor management
// - Built-in command execution (ls, cat, run, etc.)
// - File system operations through FAT driver
// - Process management and task execution
// - Rich terminal output with color support
// 
// Author: Hongye Fang
// License: MIT

use crate::filesystem::fat::{Entry, FatDriver, FAT};
use crate::memory::paging::PAGING;
use crate::memory::paging::TABLES;
use crate::multitasking::task::TASK_MANAGER;
use crate::syscalls::print::{COLOR_BLACK, COLOR_LIGHT_CYAN, COLOR_LIGHT_GREEN, COLOR_LIGHT_MAGENTA, COLOR_LIGHT_RED, COLOR_LIGHT_WHITE, PRINTER};
use crate::timer::time::Time;

// Application loading configuration
const APP_TARGET: u32 = 0x00A00000;
const APP_SIZE: u32 = 0x00010000;
const APP_SIGNATURE: u32 = 0xB16B00B5;

// Help text for available commands
const HELP: &'static str = "Available commands:
cal            - Shows current month's calendar
cat <filename> - Shows content of a file
clear          - Clears terminal screen
color          - Shows VGA text mode color
date           - Shows current datetime
echo <text>    - Outputs text
exit           - Exits current session
help           - Shows available commands
hostname       - Shows hostname
kill <pid>     - Terminates specified process
ls             - Lists root directory entries
ps             - Lists running tasks
pwd            - Shows current directory
reboot         - Reboot system
run <appname>  - Runs an application
shutdown       - Shutdowns system
ticks          - Shows current CPU ticks
timestamp      - Shows current timestamp
uname          - Shows system information
whoami         - Shows current user";

// Global shell instance for system-wide access
pub static mut SHELL: Shell = Shell {
    buffer: [0 as char; 256],
    arg: [0 as char; 11],
    cursor: 0,
};

// Main shell structure containing command buffer and state
pub struct Shell {
    buffer: [char; 256],    // Command input buffer (256 characters)
    arg: [char; 11],        // Argument storage for command parsing
    cursor: usize,          // Current cursor position in buffer
}

impl Shell {
    // Initialize the shell and display prompt
    pub fn init(&mut self) {
        self.buffer = ['\0'; 256];
        self.cursor = 0;
        unsafe {
            PRINTER.set_colors(COLOR_LIGHT_GREEN, COLOR_BLACK);
            lib::print!("root@FloraOS");
            PRINTER.set_colors(COLOR_LIGHT_WHITE, COLOR_BLACK);
            lib::print!(":");
            PRINTER.set_colors(COLOR_LIGHT_CYAN, COLOR_BLACK);
            lib::print!("/");
            PRINTER.set_colors(COLOR_LIGHT_WHITE, COLOR_BLACK);
            lib::print!("$ ");
            PRINTER.reset_colors();
        }
    }

    // Add character to command buffer and display it
    pub fn add(&mut self, c: char) {
        self.buffer[self.cursor] = c;
        self.cursor += 1;
        lib::print!("{}", c);
    }

    // Handle backspace operation
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            unsafe {
                PRINTER.delete();
            }
            self.cursor -= 1;
            self.buffer[self.cursor] = 0 as char;
        }
    }

    // Process command execution on Enter key
    pub fn enter(&mut self) {
        unsafe {
            PRINTER.new_line();
        }
        self.interpret();
        self.init();
    }

    // Main command processing and dispatch logic
    #[allow(unused_unsafe)]
    fn interpret(&mut self) {
        let command_result = self.process_commands();
        
        if !command_result {
            self.show_unknown_command_error();
        }
    }

    // Process all available commands
    fn process_commands(&mut self) -> bool {
        if self.is_command("cal") {
            unsafe { crate::shell::cal::cal(); }
            return true;
        }
        
        if self.is_command("cat") {
            let buffer_copy = self.buffer;
            unsafe { self.cat(&buffer_copy); }
            return true;
        }
        
        if self.is_command("clear") {
            unsafe { PRINTER.clear(); }
            return true;
        }
        
        if self.is_command("color") {
            unsafe { crate::shell::color::color(); }
            return true;
        }
        
        if self.is_command("date") {
            self.show_current_datetime();
            return true;
        }
        
        if self.is_command("echo") {
            let buffer_copy = self.buffer;
            unsafe { crate::shell::echo::echo(&buffer_copy); }
            return true;
        }
        
        if self.is_command("exit") {
            self.perform_exit();
            return true;
        }
        
        if self.is_command("help") {
            unsafe { lib::println!("{}", HELP); }
            return true;
        }
        
        if self.is_command("hostname") {
            unsafe { lib::println!("FloraOS"); }
            return true;
        }
        
        if self.is_command("kill") {
            let buffer_copy = self.buffer;
            unsafe { crate::shell::kill::kill(&buffer_copy); }
            return true;
        }
        
        if self.is_command("ls") {
            self.list_directory_contents();
            return true;
        }
        
        if self.is_command("ps") {
            unsafe { TASK_MANAGER.list_tasks(); }
            return true;
        }
        
        if self.is_command("pwd") {
            unsafe { lib::println!("/"); }
            return true;
        }
        
        if self.is_command("reboot") {
            self.perform_reboot();
            return true;
        }
        
        if self.is_command("run") {
            let buffer_copy = self.buffer;
            unsafe { self.run(&buffer_copy); }
            return true;
        }
        
        if self.is_command("teststr") {
            self.test_string_functions();
            return true;
        }
        
        if self.is_command("shutdown") {
            self.perform_shutdown();
            return true;
        }
        
        if self.is_command("ticks") {
            unsafe { lib::println!("{}", Time::init().get_ticks()); }
            return true;
        }
        
        if self.is_command("timestamp") {
            unsafe { lib::println!("{}", Time::init().get_timestamp()); }
            return true;
        }
        
        if self.is_command("uname") {
            unsafe { lib::println!("FloraOS v1.0 IA-32 x86"); }
            return true;
        }
        
        if self.is_command("whoami") {
            unsafe { lib::println!("root"); }
            return true;
        }
        
        // Handle empty commands
        if self.buffer[0] == '\0' || self.buffer[0] == '\n' {
            return true;
        }
        
        false
    }

    // Display current date and time
    fn show_current_datetime(&self) {
        let time = Time::init();
        unsafe {
            lib::println!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", 
                time.get_year(), 
                time.get_month(), 
                time.get_day(), 
                time.get_hour(), 
                time.get_minute(), 
                time.get_second()
            );
        }
    }

    // List directory contents
    fn list_directory_contents(&self) {
        unsafe {
            FAT.acquire().list_entries();
            FAT.free();
        }
    }

    // Show unknown command error
    fn show_unknown_command_error(&self) {
        unsafe {
            PRINTER.set_colors(COLOR_LIGHT_RED, COLOR_BLACK);
            lib::println!("Command not found!");
            PRINTER.reset_colors();
        }
    }

    // Perform system exit
    fn perform_exit(&self) {
        unsafe {
            core::arch::asm!("mov dx, 0x604", "mov ax, 0x2000", "out dx, ax", options(nostack, nomem));
        }
    }

    // Perform system reboot
    fn perform_reboot(&self) {
        unsafe {
            core::arch::asm!("mov al, 0xFE", "out 0x64, al", options(nostack, nomem));
        }
    }

    // Perform system shutdown
    fn perform_shutdown(&self) {
        unsafe {
            core::arch::asm!("mov dx, 0x604", "mov ax, 0x2000", "out dx, ax", options(nostack, nomem));
        }
    }
    
    // Test new string functions
    fn test_string_functions(&self) {
        unsafe {
            lib::println!("=== 测试新的字符串函数 ===");
            
            // 创建测试字符串
            let text = ['H', 'e', 'l', 'l', 'o', ' ', 'W', 'o', 'r', 'l', 'd', '\0', 'x', 'x', 'x'];
            let number = ['1', '2', '3', '4', '5', '\0', 'x', 'x'];
            let mixed = ['H', 'e', 'l', 'l', 'o', '1', '2', '3', '\0', 'x', 'x'];
            let empty = ['\0', 'x', 'x'];
            let whitespace = [' ', '\t', ' ', '\0', 'x', 'x'];
            
            // 测试 safe_strlen
            lib::println!("'Hello World' 长度: {}", lib::string::safe_strlen(&text));
            lib::println!("'12345' 长度: {}", lib::string::safe_strlen(&number));
            lib::println!("空字符串长度: {}", lib::string::safe_strlen(&empty));
            
            // 测试字符串类型检查
            lib::println!("'Hello World' 是字母: {}", lib::string::is_alpha_str(&text));
            lib::println!("'12345' 是数字: {}", lib::string::is_numeric_str(&number));
            lib::println!("'Hello123' 是字母数字混合: {}", lib::string::is_alphanumeric_str(&mixed));
            lib::println!("空字符串是空: {}", lib::string::is_empty_str(&empty));
            lib::println!("空白字符串是空白: {}", lib::string::is_whitespace_str(&whitespace));
            
            // 测试原有的 strlen 函数
            lib::println!("原有 strlen 结果: {}", lib::string::strlen(&text));
            
            lib::println!("=== 测试完成 ===");
        }
    }

    // Display file contents using cat command
    unsafe fn cat(&mut self, b: &[char]) {
        let start: usize = b.iter().skip(4).position(|&c| c != ' ' && c != '\0').unwrap_or(b.len());
        if start + 4 >= b.len() {
            PRINTER.set_colors(COLOR_LIGHT_MAGENTA, COLOR_BLACK);
            lib::println!("Usage: cat <filename>");
            PRINTER.reset_colors();
            return;
        }
        let end: usize = b.iter().skip(start + 4).position(|&c| c == ' ' || c == '\0').map_or(b.len(), |p| p + start + 4);
        if end <= start + 4 {
            PRINTER.set_colors(COLOR_LIGHT_MAGENTA, COLOR_BLACK);
            lib::println!("Usage: cat <filename>");
            PRINTER.reset_colors();
            return;
        }
        let mut j: usize = 0;
        for i in start + 4..end {
            self.arg[j] = b[i];
            j += 1;
        }
        for i in j..self.arg.len() {
            self.arg[i] = '\0';
        }
        let fat: &FatDriver = FAT.acquire();
        let entry: &Entry = fat.search_file(&self.arg);
        if entry.name[0] != 0 {
            fat.read_file_to_buffer(entry);
            for c in fat.buffer {
                if c != 0 {
                    lib::print!("{}", c as char);
                }
            }
            lib::println!();
        } else {
            PRINTER.set_colors(COLOR_LIGHT_RED, COLOR_BLACK);
            lib::println!("File not found!");
            PRINTER.reset_colors();
        }
        FAT.free();
    }

    // Execute application from file system
    unsafe fn run(&mut self, b: &[char]) {
        let start: usize = b.iter().skip(4).position(|&c| c != ' ' && c != '\0').unwrap_or(b.len());
        if start + 4 >= b.len() {
            unsafe {
                PRINTER.set_colors(COLOR_LIGHT_MAGENTA, COLOR_BLACK);
            }
            lib::println!("Usage: run <appname>");
            unsafe {
                PRINTER.reset_colors();
            }
            return;
        }
        let end: usize = b.iter().skip(start + 4).position(|&c| c == ' ' || c == '\0').map_or(b.len(), |p| p + start + 4);
        if end <= start + 4 {
            unsafe {
                PRINTER.set_colors(COLOR_LIGHT_MAGENTA, COLOR_BLACK);
            }
            lib::println!("Usage: run <appname>");
            unsafe {
                PRINTER.reset_colors();
            }
            return;
        }
        let mut j: usize = 0;
        for i in start + 4..end {
            self.arg[j] = b[i];
            j += 1;
        }
        for i in j..self.arg.len() {
            self.arg[i] = '\0';
        }
        let fat: &FatDriver = FAT.acquire();
        let entry: &Entry = fat.search_file(&self.arg);
        if entry.name[0] != 0 {
            let target: u32 = APP_TARGET + (TASK_MANAGER.get_free_slot() as u32 * APP_SIZE);
            TABLES[8].set(target);
            PAGING.set_table(8, &TABLES[8]);
            fat.read_file_to_target(&entry, target as *mut u32);
            if *(target as *mut u32) == APP_SIGNATURE {
                TASK_MANAGER.add_task(target + 4);
            } else {
                unsafe {
                    PRINTER.set_colors(COLOR_LIGHT_RED, COLOR_BLACK);
                }
                lib::println!("This file is not a valid executable!");
                unsafe {
                    PRINTER.reset_colors();
                }
            }
        } else {
            PRINTER.set_colors(COLOR_LIGHT_RED, COLOR_BLACK);
            lib::println!("Application not found!");
            PRINTER.reset_colors();
        }
        FAT.free();
    }

    // Check if buffer matches a specific command
    fn is_command(&self, command: &str) -> bool {
        let command_len: usize = command.len();
        for (i, command_char) in command.chars().enumerate() {
            let buffer_char: char = self.buffer[i].to_ascii_lowercase();
            if buffer_char == '\0' || buffer_char != command_char.to_ascii_lowercase() {
                return false;
            }
        }
        self.buffer[command_len].to_ascii_lowercase() == ' ' || self.buffer[command_len] == '\0'
    }
}