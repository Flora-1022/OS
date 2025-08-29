/*
 * ========================================
 * FloraOS Kernel: Exception Handlers
 * ========================================
 * Purpose:  CPU exception management
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use core::arch::naked_asm;
use crate::syscalls::print::{COLOR_BLUE, COLOR_LIGHT_WHITE, PRINTER};

/// 通用异常处理器
/// 
/// 当CPU发生异常时，此函数会被调用。它会：
/// 1. 清屏并设置错误显示颜色
/// 2. 显示错误信息和系统状态
/// 3. 根据异常类型显示具体描述
/// 4. 显示技术信息（寄存器状态等）
/// 5. 进入无限循环，停止系统
/// 
/// # 参数
/// * `int` - 异常编号（0x00-0x15）
/// * `eip` - 发生异常时的指令指针
/// * `cs` - 代码段寄存器值
/// * `eflags` - 扩展标志寄存器值
#[no_mangle]
pub extern "C" fn exception_handler(int: u32, eip: u32, cs: u32, eflags: u32) {
    // 设置错误显示样式
    unsafe {
        PRINTER.set_colors(COLOR_LIGHT_WHITE, COLOR_BLUE);
        PRINTER.clear();
    }
    
    // 显示错误页面标题
    lib::println!();
    lib::println!("  ========== FloraOS v1.0 ==========                            By Hongye Fang");
    lib::println!();
    lib::println!("  SERIOUS KERNEL ERROR!");
    lib::println!();
    lib::println!("  FloraOS has encountered a fatal error and the system has been halted.");
    lib::println!();
    lib::println!();
    lib::println!();
    lib::println!();
    
    // 显示异常描述
    lib::println!("  EXCEPTION DESCRIPTION:");
    lib::println!();
    
    // 根据异常编号显示具体描述
    let exception_name = match int {
        0x00 => "DIVISION ERROR!",
        0x01 => "DEBUG EXCEPTION!",
        0x02 => "NMI INTERRUPT!",
        0x03 => "BREAKPOINT!",
        0x04 => "OVERFLOW!",
        0x05 => "BOUND RANGE EXCEEDED!",
        0x06 => "INVALID OPCODE (UNDEFINED OPCODE)!",
        0x07 => "DEVICE NOT AVAILABLE (NO MATH COPROCESSOR)!",
        0x08 => "DOUBLE FAULT!",
        0x09 => "COPROCESSOR SEGMENT OVERRUN!",
        0x0A => "INVALID TSS!",
        0x0B => "SEGMENT NOT PRESENT!",
        0x0C => "STACK-SEGMENT FAULT!",
        0x0D => "GENERAL PROTECTION!",
        0x0E => "PAGE FAULT!",
        0x10 => "x87 FPU FLOATING-POINT ERROR (MATH ERROR)!",
        0x11 => "ALIGNMENT CHECK!",
        0x12 => "MACHINE CHECK!",
        0x13 => "SIMD FLOATING-POINT EXCEPTION!",
        0x14 => "VIRTUALIZATION EXCEPTION!",
        0x15 => "CONTROL PROTECTION EXCEPTION!",
        _ => "UNKNOWN EXCEPTION!",
    };
    
    lib::println!("    {}", exception_name);
    lib::println!();
    lib::println!();
    
    // 显示技术信息
    lib::println!("  TECHNICAL INFORMATION:");
    lib::println!();
    lib::println!("    ERROR_CODE      : 0x{:02X} ({})", int, int);
    lib::println!("    INSTRUCTION_PTR : 0x{:08X}", eip);
    lib::println!("    CODE_SEGMENT    : 0x{:04X}", cs);
    lib::println!("    EXTENDED_FLAGS  : 0b{:032b}", eflags);
    lib::println!();
    lib::println!();
    
    // 显示用户提示
    lib::print!("  Please restart your computer. :)");
    
    // 进入无限循环，停止系统
    loop {}
}

#[unsafe(naked)]
pub extern "C" fn division_error() {
    naked_asm!(
        "push 0x00",
        "call exception_handler",
        "add esp, 4",
        "iretd",
    );
}

#[unsafe(naked)]
pub extern "C" fn debug_exception() {
    naked_asm!(
        "push 0x01",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn mni_interrupt() {
    naked_asm!(
        "push 0x02",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn breakpoint() {
    naked_asm!(
        "push 0x03",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn overflow() {
    naked_asm!(
        "push 0x04",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn bound_range_exceeded() {
    naked_asm!(
        "push 0x05",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn invalid_opcode() {
    naked_asm!(
        "push 0x06",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn device_not_available() {
    naked_asm!(
        "push 0x07",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn double_fault() {
    naked_asm!(
        "push 0x08",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn coprocessor_segment_overrun() {
    naked_asm!(
        "push 0x09",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn invalid_tss() {
    naked_asm!(
        "push 0x0A",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn segment_not_present() {
    naked_asm!(
        "push 0x0B",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn stack_segment_fault() {
    naked_asm!(
        "push 0x0C",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn general_protection() {
    naked_asm!(
        "push 0x0D",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn page_fault() {
    naked_asm!(
        "push 0x0E",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn x87_fpu_floating_point_error() {
    naked_asm!(
        "push 0x10",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn alignment_check() {
    naked_asm!(
        "push 0x11",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn machine_check() {
    naked_asm!(
        "push 0x12",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn simd_floating_point_exception() {
    naked_asm!(
        "push 0x13",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]

pub extern "C" fn virtualization_exception() {
    naked_asm!(
        "push 0x14",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn control_protection_exception() {
    naked_asm!(
        "push 0x15",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}

#[unsafe(naked)]
pub extern "C" fn generic_handler() {
    naked_asm!(
        "push 0xFF",
        "call exception_handler",
        "add esp, 4",
        "iretd",
        // options(noreturn),
    );
}