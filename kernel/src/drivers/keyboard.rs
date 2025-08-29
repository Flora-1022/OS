/*
 * ========================================
 * FloraOS Kernel: Keyboard Driver
 * ========================================
 * Purpose:  Input device handling
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use crate::drivers::pic::PICS;
use crate::shell::shell::SHELL;
use core::arch::naked_asm;
use core::arch::asm;

/// 键盘中断号
pub const KEYBOARD_INT: u8 = 33;

pub struct Keyboard {
    /// 左Shift键状态
    left_shift: bool,
    /// 右Shift键状态
    right_shift: bool,
    /// 左Ctrl键状态
    left_ctrl: bool,
    /// 右Ctrl键状态
    right_ctrl: bool,
    /// 左Alt键状态
    left_alt: bool,
    /// 右Alt键状态
    right_alt: bool,
    /// Caps Lock状态
    caps_lock: bool,
}

/// 全局键盘实例
/// 
/// 注意：这是一个静态可变变量，在多线程环境中需要小心使用
pub static mut KEYBOARD: Keyboard = Keyboard {
    left_shift: false,
    right_shift: false,
    left_ctrl: false,
    right_ctrl: false,
    left_alt: false,
    right_alt: false,
    caps_lock: false,
};

/// 键盘映射结构体
/// 
/// 定义扫描码与对应字符的映射关系，包括普通状态和Shift状态
#[derive(Copy, Clone, Debug)]
struct KeyMap {
    /// 扫描码
    scancode: u8,
    /// 普通状态下的字符
    normal: char,
    /// Shift状态下的字符
    shifted: char,
}

/// 键盘映射表
/// 
/// 包含所有可打印字符的扫描码映射
/// 扫描码基于标准PS/2键盘布局
static KEYMAP: &[KeyMap] = &[
    // 数字键行
    KeyMap { scancode: 0x02, normal: '1', shifted: '!' },
    KeyMap { scancode: 0x03, normal: '2', shifted: '@' },
    KeyMap { scancode: 0x04, normal: '3', shifted: '#' },
    KeyMap { scancode: 0x05, normal: '4', shifted: '$' },
    KeyMap { scancode: 0x06, normal: '5', shifted: '%' },
    KeyMap { scancode: 0x07, normal: '6', shifted: '^' },
    KeyMap { scancode: 0x08, normal: '7', shifted: '&' },
    KeyMap { scancode: 0x09, normal: '8', shifted: '*' },
    KeyMap { scancode: 0x0A, normal: '9', shifted: '(' },
    KeyMap { scancode: 0x0B, normal: '0', shifted: ')' },
    KeyMap { scancode: 0x0C, normal: '-', shifted: '_' },
    KeyMap { scancode: 0x0D, normal: '=', shifted: '+' },
    
    // 字母键 - 第一行
    KeyMap { scancode: 0x10, normal: 'q', shifted: 'Q' },
    KeyMap { scancode: 0x11, normal: 'w', shifted: 'W' },
    KeyMap { scancode: 0x12, normal: 'e', shifted: 'E' },
    KeyMap { scancode: 0x13, normal: 'r', shifted: 'R' },
    KeyMap { scancode: 0x14, normal: 't', shifted: 'T' },
    KeyMap { scancode: 0x15, normal: 'y', shifted: 'Y' },
    KeyMap { scancode: 0x16, normal: 'u', shifted: 'U' },
    KeyMap { scancode: 0x17, normal: 'i', shifted: 'I' },
    KeyMap { scancode: 0x18, normal: 'o', shifted: 'O' },
    KeyMap { scancode: 0x19, normal: 'p', shifted: 'P' },
    
    // 字母键 - 第二行
    KeyMap { scancode: 0x1E, normal: 'a', shifted: 'A' },
    KeyMap { scancode: 0x1F, normal: 's', shifted: 'S' },
    KeyMap { scancode: 0x20, normal: 'd', shifted: 'D' },
    KeyMap { scancode: 0x21, normal: 'f', shifted: 'F' },
    KeyMap { scancode: 0x22, normal: 'g', shifted: 'G' },
    KeyMap { scancode: 0x23, normal: 'h', shifted: 'H' },
    KeyMap { scancode: 0x24, normal: 'j', shifted: 'J' },
    KeyMap { scancode: 0x25, normal: 'k', shifted: 'K' },
    KeyMap { scancode: 0x26, normal: 'l', shifted: 'L' },
    
    // 字母键 - 第三行
    KeyMap { scancode: 0x2C, normal: 'z', shifted: 'Z' },
    KeyMap { scancode: 0x2D, normal: 'x', shifted: 'X' },
    KeyMap { scancode: 0x2E, normal: 'c', shifted: 'C' },
    KeyMap { scancode: 0x2F, normal: 'v', shifted: 'V' },
    KeyMap { scancode: 0x30, normal: 'b', shifted: 'B' },
    KeyMap { scancode: 0x31, normal: 'n', shifted: 'N' },
    KeyMap { scancode: 0x32, normal: 'm', shifted: 'M' },
    
    // 标点符号键
    KeyMap { scancode: 0x1A, normal: '[', shifted: '{' },
    KeyMap { scancode: 0x1B, normal: ']', shifted: '}' },
    KeyMap { scancode: 0x2B, normal: '\\', shifted: '|' },
    KeyMap { scancode: 0x27, normal: ';', shifted: ':' },
    KeyMap { scancode: 0x28, normal: '\'', shifted: '"' },
    KeyMap { scancode: 0x33, normal: ',', shifted: '<' },
    KeyMap { scancode: 0x34, normal: '.', shifted: '>' },
    KeyMap { scancode: 0x35, normal: '/', shifted: '?' },
    KeyMap { scancode: 0x29, normal: '`', shifted: '~' },
    
    // 空格键
    KeyMap { scancode: 0x39, normal: ' ', shifted: ' ' },
];

/// 键盘中断处理函数（裸函数）
/// 
/// 这是一个汇编级别的中断处理函数，负责保存寄存器状态并调用实际的处理器
#[unsafe(naked)]
pub extern "C" fn keyboard() {
    naked_asm!(
        // 保存所有通用寄存器
        "push 0x6D6E6276",  // 保存寄存器状态
        "push 0x63787A6C",
        "push 0x6B6A6867",
        "push 0x66647361",
        "push 0x706F6975",
        "push 0x79747265",
        "push 0x77713039",
        "push 0x38373635",
        "push 0x34333231",
        "call keyboard_handler",  // 调用实际的键盘处理函数
        "add esp, 36",           // 恢复栈指针
        "iretd",                 // 从中断返回
    );
}

/// 将扫描码转换为对应的字符
/// 
/// 根据当前的修饰键状态（Shift、Caps Lock）返回正确的字符
/// 
/// # 参数
/// * `scancode` - 键盘扫描码
/// 
/// # 返回值
/// * 对应的字符，如果没有找到映射则返回空字符
fn scancode_to_char(scancode: u8) -> char {
    // 获取当前修饰键状态
    let shift_pressed: bool = unsafe { KEYBOARD.left_shift || KEYBOARD.right_shift };
    let caps_lock: bool = unsafe { KEYBOARD.caps_lock };
    
    // 在键盘映射表中查找对应的字符
    for key in KEYMAP.iter() {
        if key.scancode == scancode {
            let mut character = if shift_pressed {
                key.shifted  // Shift按下时使用shifted字符
            } else {
                key.normal   // 普通状态使用normal字符
            };
            
            // 处理字母字符的大小写
            if character.is_ascii_alphabetic() {
                if caps_lock && !shift_pressed || !caps_lock && shift_pressed {
                    character = character.to_ascii_uppercase();
                } else {
                    character = character.to_ascii_lowercase();
                }
            }
            return character;
        }
    }
    
    // 没有找到映射，返回空字符
    '\0'
}

/// 键盘中断处理函数
/// 
/// 这是实际的键盘处理逻辑，负责：
/// 1. 读取扫描码
/// 2. 处理特殊键（修饰键、功能键）
/// 3. 转换字符并发送到shell
/// 4. 结束中断
#[allow(improper_ctypes_definitions)]
#[no_mangle]
pub extern "C" fn keyboard_handler() {
    // 静态变量用于跟踪E0前缀（扩展键）
    static mut E0_PREFIX: bool = false;
    let mut scancode: u8;
    
    unsafe {
        // 从键盘数据端口读取扫描码
        asm!("in al, dx", out("al") scancode, in("dx") 0x60u16);
        
        // 检查是否为E0前缀（扩展键）
        if scancode == 0xE0 {
            // 读取实际的扫描码
            asm!("in al, dx", out("al") scancode, in("dx") 0x60u16);
            E0_PREFIX = true;
        }
        
        // 结束中断，允许下一个中断
        PICS.end_interrupt(KEYBOARD_INT);
        
        // 处理E0前缀的扩展键
        if E0_PREFIX {
            match scancode {
                0x1D => KEYBOARD.right_ctrl = true,
                0x9D => KEYBOARD.right_ctrl = false,
                0x38 => KEYBOARD.right_alt = true,
                0xB8 => KEYBOARD.right_alt = false,
                _ => {} // 忽略其他扩展键
            }
            E0_PREFIX = false;
        } else {
            // 处理普通键和左修饰键
            match scancode {
                // Shift键处理
                0x2A => KEYBOARD.left_shift = true,
                0xAA => KEYBOARD.left_shift = false,
                0x36 => KEYBOARD.right_shift = true,
                0xB6 => KEYBOARD.right_shift = false,
                
                // Ctrl键处理
                0x1D => KEYBOARD.left_ctrl = true,
                0x9D => KEYBOARD.left_ctrl = false,
                
                // Alt键处理
                0x38 => KEYBOARD.left_alt = true,
                0xB8 => KEYBOARD.left_alt = false,
                
                // 特殊功能键
                0x3A => {
                    KEYBOARD.caps_lock = !KEYBOARD.caps_lock;
                    return; // Caps Lock不需要进一步处理
                }
                0x0E => {
                    SHELL.backspace(); // 发送退格到shell
                    return;
                }
                0x1C => {
                    SHELL.enter(); // 发送回车到shell
                    return;
                }
                _ => {} // 忽略其他特殊键
            }
        }
        
        // 尝试将扫描码转换为字符
        let key: char = scancode_to_char(scancode);
        if key != '\0' {
            // 如果成功转换，将字符添加到shell
            SHELL.add(key);
        }
    }
}