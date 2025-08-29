/*
 * ========================================
 * FloraOS Kernel: Interrupt Descriptor Table
 * ========================================
 * Purpose:  IDT setup and management
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use crate::interrupts::exceptions;
use core::arch::asm;
use core::mem::size_of;

/// IDT表条目数量 (x86架构支持256个中断向量)
const IDT_ENTRIES: usize = 256;

/// 默认IDT条目模板
/// 
/// 用于初始化所有IDT条目，包含：
/// - 段选择器：指向内核代码段
/// - 标志位：32位中断门，特权级0，存在位为1
pub static IDT_ENTRY: IdtEntry = {
    // 构建段选择器 (RPL=00, TI=0, Index=1)
    let segment_selector: u16 = {
        let rpl = 0b00 << 0;    // 请求特权级 = 0
        let ti = 0b0 << 2;      // 表指示器 = 0 (GDT)
        let index = 0b1 << 3;   // 段索引 = 1
        rpl | ti | index
    };

    let reserved: u8 = 0;       // 保留字段，必须为0

    // 构建标志字节
    let flags: u8 = {
        let gate_type = 0xe << 0; // 门类型 = 1110 (32位中断门)
        let zero = 0 << 3;        // 保留位 = 0
        let dpl = 0 << 5;         // 描述符特权级 = 0
        let p = 1 << 7;           // 存在位 = 1
        gate_type | zero | dpl | p
    };

    IdtEntry {
        offset_low: 0,           // 偏移量低16位 (稍后设置)
        segment_selector,         // 段选择器
        reserved,                 // 保留字段
        flags,                    // 标志字节
        offset_high: 0,          // 偏移量高16位 (稍后设置)
    }
};

/// 全局中断描述符表
/// 
/// 包含256个中断向量条目，每个条目指向相应的中断处理器
pub static mut IDT: InterruptDescriptorTable = InterruptDescriptorTable {
    entries: [IDT_ENTRY; IDT_ENTRIES]
};

/// 中断描述符表条目结构
/// 
/// 每个条目描述一个中断向量的属性，包括：
/// - 中断处理器的地址
/// - 段选择器
/// - 特权级和类型标志
#[derive(Copy, Clone, Debug)]
#[repr(C, packed)]
pub struct IdtEntry {
    offset_low: u16,        // 中断处理器偏移量低16位
    segment_selector: u16,  // 段选择器
    reserved: u8,           // 保留字段
    flags: u8,              // 标志字节
    offset_high: u16,       // 中断处理器偏移量高16位
}

impl IdtEntry {
    /// 设置中断处理器的地址
    /// 
    /// # 参数
    /// * `offset` - 32位中断处理器地址
    pub fn set(&mut self, offset: u32) {
        // 将32位地址分解为低16位和高16位
        self.offset_low = ((offset << 16) >> 16) as u16;
        self.offset_high = (offset >> 16) as u16;
    }
}

/// IDT描述符结构
/// 
/// 用于lidt指令，包含IDT的大小和地址
#[repr(C, packed)]
pub struct IdtDescriptor {
    size: u16,                                      // IDT大小减1
    offset: *const InterruptDescriptorTable,        // IDT基地址
}

/// 中断描述符表结构
/// 
/// 包含256个中断向量条目的数组
#[repr(C, packed)]
pub struct InterruptDescriptorTable {
    entries: [IdtEntry; IDT_ENTRIES],
}

impl InterruptDescriptorTable {
    /// 初始化IDT表
    /// 
    /// 将所有中断向量设置为通用异常处理器
    pub fn init(&mut self) {
        for i in 0..IDT_ENTRIES {
            self.add(i, exceptions::generic_handler as u32);
        }
    }

    /// 添加中断处理器
    /// 
    /// # 参数
    /// * `int` - 中断向量号
    /// * `handler` - 中断处理器函数地址
    pub fn add(&mut self, int: usize, handler: u32) {
        self.entries[int].set(handler);
    }

    /// 加载IDT到CPU
    /// 
    /// 使用lidt指令将IDT描述符加载到IDTR寄存器
    pub fn load(&self) {
        let descriptor = IdtDescriptor {
            size: (IDT_ENTRIES * size_of::<IdtEntry>() - 1) as u16,
            offset: self,
        };
        unsafe {
            asm!("lidt [{0:e}]", in(reg) &descriptor);
        }
    }

    /// 添加所有CPU异常处理器
    /// 
    /// 将各种CPU异常绑定到相应的处理器函数
    pub fn add_exceptions(&mut self) {
        // 硬件异常 (0x00-0x1F)
        self.add(0x00, exceptions::division_error as u32);                    // 除零错误
        self.add(0x01, exceptions::debug_exception as u32);                   // 调试异常
        self.add(0x02, exceptions::mni_interrupt as u32);                     // NMI中断
        self.add(0x03, exceptions::breakpoint as u32);                        // 断点
        self.add(0x04, exceptions::overflow as u32);                          // 溢出
        self.add(0x05, exceptions::bound_range_exceeded as u32);              // 边界检查失败
        self.add(0x06, exceptions::invalid_opcode as u32);                    // 无效操作码
        self.add(0x07, exceptions::device_not_available as u32);              // 设备不可用
        self.add(0x08, exceptions::double_fault as u32);                      // 双重故障
        self.add(0x09, exceptions::coprocessor_segment_overrun as u32);       // 协处理器段溢出
        self.add(0x0A, exceptions::invalid_tss as u32);                       // 无效TSS
        self.add(0x0B, exceptions::segment_not_present as u32);               // 段不存在
        self.add(0x0C, exceptions::stack_segment_fault as u32);               // 栈段故障
        self.add(0x0D, exceptions::general_protection as u32);                // 通用保护
        self.add(0x0E, exceptions::page_fault as u32);                        // 页错误
        self.add(0x10, exceptions::x87_fpu_floating_point_error as u32);      // x87 FPU错误
        self.add(0x11, exceptions::alignment_check as u32);                   // 对齐检查
        self.add(0x12, exceptions::machine_check as u32);                     // 机器检查
        self.add(0x13, exceptions::simd_floating_point_exception as u32);     // SIMD浮点异常
        self.add(0x14, exceptions::virtualization_exception as u32);          // 虚拟化异常
        self.add(0x15, exceptions::control_protection_exception as u32);      // 控制保护异常
    }
}