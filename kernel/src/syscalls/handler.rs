/*
 * ========================================
 * FloraOS Kernel: System Call Handler
 * ========================================
 * Purpose:  System call processing
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use core::arch::naked_asm;
use crate::drivers::pic::PICS;
use crate::multitasking::task::TASK_MANAGER;
use crate::syscalls::print;
use core::arch::asm;
use core::slice;
use core::str;

/// 系统调用中断向量号
pub const SYSCALL_INT: u8 = 0x80;

/// 系统调用入口点
/// 
/// 这是一个裸函数，负责：
/// 1. 保存系统调用参数 (eax, ebx, ecx)
/// 2. 调用实际的处理器函数
/// 3. 清理栈
/// 4. 从中断返回
#[unsafe(naked)]
pub extern "C" fn syscall() {
    naked_asm!(
        "push eax",           // 保存系统调用号
        "push ebx",           // 保存第一个参数
        "push ecx",           // 保存第二个参数
        "call syscall_handler", // 调用系统调用处理器
        "add esp, 12",        // 清理栈 (3个参数 * 4字节)
        "iretd",              // 从中断返回
    );
}

/// 系统调用实际处理器
/// 
/// 根据系统调用号执行相应的系统服务：
/// - 0: 打印字符串
/// - 1: 移除当前任务
/// 
/// # 参数
/// * `ecx` - 第二个参数 (字符串长度)
/// * `ebx` - 第一个参数 (字符串指针)
/// * `eax` - 系统调用号
#[no_mangle]
pub extern "C" fn syscall_handler(ecx: u32, ebx: u32, eax: u32) {
    unsafe {
        match eax {
            // 系统调用 0: 打印字符串
            0 => {
                // 从原始指针创建字符串切片
                let s = {
                    let slice = slice::from_raw_parts(ebx as *const u8, ecx as usize);
                    str::from_utf8(slice)
                };
                
                // 打印字符串 (忽略UTF-8错误)
                print::PRINTER.prints(s.unwrap());
            }
            
            // 系统调用 1: 移除当前任务
            1 => {
                TASK_MANAGER.remove_current_task();
            }
            
            // 未知系统调用号
            _ => {
                // 暂时忽略未知系统调用
            }
        }
        
        // 通知PIC中断处理完成
        PICS.end_interrupt(SYSCALL_INT);
    }
}