/*
 * ========================================
 * FloraOS Bootloader: Main Entry
 * ========================================
 * Purpose:  Bootloader initialization
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

#![no_std]
#![no_main]
#[macro_use]

// 模块声明
mod print;
mod disk;
mod gdt;

// 标准库导入
use core::arch::asm;
use core::panic::PanicInfo;

// 本地模块导入
use disk::DISK;
use gdt::GDT;

// ============================================================================
// 常量定义
// ============================================================================

/// 内核在磁盘上的起始LBA地址
const KERNEL_LBA: u64 = 4096;

/// 内核大小(扇区数)
const KERNEL_SIZE: u16 = 2048;

/// 内核加载缓冲区地址
const KERNEL_BUFFER: u16 = 0xBE00;

/// 内核在内存中的目标地址(1MB以上)
const KERNEL_TARGET: u32 = 0x00100000;

// ============================================================================
// 核心功能函数
// ============================================================================

/// 切换到虚幻模式(Unreal Mode)
/// 
/// 虚幻模式允许在实模式下访问超过1MB的内存空间
/// 这是从实模式到保护模式的过渡状态
fn switch_to_unreal_mode() {
    // 保存当前段寄存器值
    let ds: u16;
    let ss: u16;
    
    unsafe {
        asm!("mov {0:x}, ds", out(reg) ds);
        asm!("mov {0:x}, ss", out(reg) ss);
    }

    // 加载全局描述符表
    GDT.load();

    // 临时启用保护模式以设置段描述符
    unsafe {
        let mut cr0: u32;
        asm!("mov {0:e}, cr0", out(reg) cr0);
        
        // 设置保护模式位
        let cr0_protected = cr0 | 1;
        asm!("mov cr0, {0:e}", in(reg) cr0_protected);
        
        // 设置段选择子
        asm!("mov {0:x}, 0x10", "mov ds, {0:x}", "mov ss, {0:x}", out(reg) _);
        
        // 恢复实模式
        asm!("mov cr0, {0:e}", in(reg) cr0);
        asm!("mov ds, {0:x}", in(reg) ds);
        asm!("mov ss, {0:x}", in(reg) ss);
    }
}

/// 切换到32位保护模式
/// 
/// 完成内核加载后，切换到保护模式并跳转到内核执行
fn switch_to_protected_mode() {
    unsafe {
        // 启用保护模式
        asm!("mov eax, cr0", "or al, 1", "mov cr0, eax");
        
        // 准备跳转参数
        asm!("push {0:e}", in(reg) KERNEL_TARGET);
        
        // 长跳转到32位代码段
        asm!("ljmp $0x8, $2f", "2:", options(att_syntax));
        
        // 32位代码段设置
        asm!(
            ".code32",
            // 设置数据段寄存器
            "mov {0:e}, 0x10",
            "mov ds, {0:e}",
            "mov es, {0:e}",
            "mov ss, {0:e}",
            // 恢复内核地址并调用
            "pop {1:e}",
            "call {1:e}",
            out(reg) _,
            in(reg) KERNEL_TARGET,
        );
    }
}

// ============================================================================
// 主程序入口点
// ============================================================================

/// 引导程序主入口点
/// 
/// 执行流程:
/// 1. 切换到虚幻模式
/// 2. 从磁盘加载内核
/// 3. 加载全局描述符表
/// 4. 切换到保护模式
/// 5. 跳转到内核执行
#[no_mangle]
#[link_section = ".start"]
pub extern "C" fn _start() -> ! {
    // 步骤1: 切换到虚幻模式
    println!("[INFO] 正在切换到虚幻模式...");
    switch_to_unreal_mode();
    
    // 步骤2: 加载内核
    println!("[INFO] 正在从磁盘加载内核...");
    unsafe {
        DISK.init(KERNEL_LBA, KERNEL_BUFFER);
        DISK.read_sectors(KERNEL_SIZE, KERNEL_TARGET);
    }
    
    // 步骤3: 加载全局描述符表
    println!("[INFO] 正在加载全局描述符表...");
    GDT.load();
    
    // 步骤4: 切换到保护模式
    println!("[INFO] 正在切换到保护模式...");
    switch_to_protected_mode();
    
    // 正常情况下不会执行到这里
    loop {}
}

/// 引导程序加载失败处理函数
#[no_mangle]
pub extern "C" fn fail() -> ! {
    println!("[ERROR] 引导程序加载失败!");
    loop {}
}

// ============================================================================
// 错误处理
// ============================================================================

/// 恐慌处理函数
/// 
/// 当程序遇到不可恢复的错误时调用
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("[PANIC] Info: {}", info);
    loop {}
}