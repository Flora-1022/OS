/*
 * ========================================
 * FloraOS Bootloader: GDT Setup
 * ========================================
 * Purpose:  Global Descriptor Table
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use core::mem::size_of;

// ============================================================================
// 常量定义
// ============================================================================

/// GDT条目数量
const GDT_ENTRIES: usize = 3;

// ============================================================================
// 全局实例
// ============================================================================

/// 全局描述符表实例
/// 
/// 包含三个条目:
/// - 空条目(索引0)
/// - 代码段描述符(索引1)
/// - 数据段描述符(索引2)
pub static GDT: GlobalDescriptorTable = {
    // 段限制: 4GB (0xFFFFF)
    let limit: u64 = {
        let limit_low: u64 = 0xFFFF << 0;    // 低16位
        let limit_high: u64 = 0xF << 48;     // 高4位
        limit_low | limit_high
    };

    // 段基址: 0x00000000 (平坦内存模型)
    let base: u64 = {
        let base_low: u64 = 0x0000 << 16;   // 基址低16位
        let base_high: u64 = 0x00 << 56;    // 基址高8位
        base_low | base_high
    };

    // 访问权限字节
    let access: u64 = {
        let p: u64 = 0b1 << 47;   // Present位(存在)
        let dpl: u64 = 0b00 << 46; // Descriptor Privilege Level(特权级0)
        let s: u64 = 0b1 << 44;   // System位(系统段)
        let e: u64 = 0b0 << 43;   // Executable位(可执行)
        let dc: u64 = 0b0 << 42;  // Direction/Conforming位
        let rw: u64 = 0b1 << 41;  // Readable/Writable位(可读/可写)
        let a: u64 = 0b0 << 40;   // Accessed位(已访问)
        p | dpl | s | e | dc | rw | a
    };

    // 标志位
    let flags: u64 = {
        let g: u64 = 0b1 << 55;   // Granularity位(4KB粒度)
        let db: u64 = 0b1 << 54;  // Default Operation Size位(32位)
        let l: u64 = 0b0 << 53;   // Long Mode位(非64位模式)
        let r: u64 = 0b0 << 52;   // Reserved位(保留)
        g | db | l | r
    };

    // 代码段特殊标志
    let executable: u64 = 0b1 << 43; // 可执行位

    // 构造GDT条目
    let zero = GdtEntry { entry: 0 }; // 空条目

    let code = GdtEntry { 
        entry: limit | base | access | flags | executable 
    }; // 代码段

    let data = GdtEntry { 
        entry: limit | base | access | flags 
    }; // 数据段

    GlobalDescriptorTable {
        entries: [zero, code, data]
    }
};

// ============================================================================
// 数据结构定义
// ============================================================================

/// GDT条目结构
/// 
/// 每个条目占用8字节，描述一个内存段
#[derive(Copy, Clone, Debug)]
#[repr(C, packed)]
pub struct GdtEntry {
    /// 64位条目值
    entry: u64,
}

/// 全局描述符表结构
/// 
/// 包含多个GDT条目，用于内存分段管理
#[repr(C, packed)]
pub struct GlobalDescriptorTable {
    /// GDT条目数组
    entries: [GdtEntry; GDT_ENTRIES],
}

/// GDT描述符结构
/// 
/// 用于lgdt指令的参数
#[repr(C, packed)]
pub struct GdtDescriptor {
    /// GDT大小(字节数-1)
    size: u16,
    /// GDT基址指针
    offset: *const GlobalDescriptorTable,
}

// ============================================================================
// GDT操作实现
// ============================================================================

impl GlobalDescriptorTable {
    /// 加载GDT到处理器
    /// 
    /// 使用lgdt指令将GDT信息加载到GDTR寄存器
    /// 这是进入保护模式前的必要步骤
    pub fn load(&self) {
        // 构造GDT描述符
        let descriptor = GdtDescriptor {
            size: (GDT_ENTRIES * size_of::<GdtEntry>() - 1) as u16,
            offset: self,
        };

        // 执行lgdt指令
        unsafe {
            core::arch::asm!("lgdt [{0:e}]", in(reg) &descriptor);
        }
    }
}