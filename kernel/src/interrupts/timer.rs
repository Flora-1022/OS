/*
 * ========================================
 * FloraOS Kernel: Timer Interrupt Handler
 * ========================================
 * Purpose:  System timer management
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use core::arch::naked_asm;
use crate::drivers::pic::PICS;
use crate::multitasking::task::CPUState;
use crate::multitasking::task::TASK_MANAGER;
use crate::memory::paging::PAGING;
use crate::memory::paging::TABLES;

/// 定时器中断向量号
pub const TIMER_INT: u8 = 32;

/// 应用程序内存映射起始地址
const APP_TARGET: u32 = 0x00a0_0000;

/// 每个应用程序的内存大小 (64KB)
const APP_SIZE: u32 = 0x0001_0000;

/// 定时器中断处理器入口点
/// 
/// 这是一个裸函数，负责：
/// 1. 禁用中断 (cli)
/// 2. 保存所有寄存器状态
/// 3. 调用实际的处理器函数
/// 4. 恢复寄存器状态
/// 5. 重新启用中断 (sti)
/// 6. 从中断返回
#[unsafe(naked)]
pub extern "C" fn timer() {
    naked_asm!(
        "cli",                  // 禁用中断
        "push ebp",            // 保存基址指针
        "push edi",            // 保存目标索引寄存器
        "push esi",            // 保存源索引寄存器
        "push edx",            // 保存数据寄存器
        "push ecx",            // 保存计数器寄存器
        "push ebx",            // 保存基址寄存器
        "push eax",            // 保存累加器寄存器
        "push esp",            // 保存栈指针
        "call timer_handler",   // 调用实际的处理器函数
        "mov esp, eax",        // 恢复栈指针
        "pop eax",             // 恢复累加器寄存器
        "pop ebx",             // 恢复基址寄存器
        "pop ecx",             // 恢复计数器寄存器
        "pop edx",             // 恢复数据寄存器
        "pop esi",             // 恢复源索引寄存器
        "pop edi",             // 恢复目标索引寄存器
        "pop ebp",             // 恢复基址指针
        "sti",                 // 重新启用中断
        "iretd",               // 从中断返回
    );
}

/// 定时器中断实际处理器
/// 
/// 此函数执行定时器中断的核心逻辑：
/// 1. 调用任务管理器进行任务调度
/// 2. 更新内存页表以映射新任务的内存空间
/// 3. 通知PIC中断处理完成
/// 
/// # 参数
/// * `esp` - 当前任务的栈指针
/// 
/// # 返回值
/// * 新任务的栈指针
#[no_mangle]
pub extern "C" fn timer_handler(esp: u32) -> u32 {
    unsafe {
        // 执行任务调度，获取新任务的栈指针
        let new_esp: u32 = TASK_MANAGER.schedule(esp as *mut CPUState) as u32;
        
        // 获取当前任务槽位
        let slot = TASK_MANAGER.get_current_slot();
        
        // 计算新任务的内存映射地址
        let target = APP_TARGET + (slot as u32 * APP_SIZE);
        
        // 更新页表以映射新任务的内存空间
        TABLES[8].set(target);
        PAGING.set_table(8, &TABLES[8]);
        
        // 通知PIC中断处理完成
        PICS.end_interrupt(TIMER_INT);
        
        // 返回新任务的栈指针
        new_esp
    }
}