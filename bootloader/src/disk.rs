/*
 * ========================================
 * FloraOS Bootloader: Disk Access
 * ========================================
 * Purpose:  Storage device interface
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use core::mem::size_of;

// ============================================================================
// 常量定义
// ============================================================================

/// 标准扇区大小(字节)
const SECTOR_SIZE: u64 = 512;

// ============================================================================
// 全局实例
// ============================================================================

/// 全局磁盘访问实例
pub static mut DISK: Disk = Disk {
    lba: 0,
    buffer: 0,
};

// ============================================================================
// 数据结构定义
// ============================================================================

/// 磁盘地址包(Disk Address Packet)
/// 
/// 用于BIOS INT 13h扩展功能的参数结构
/// 支持LBA模式和大于8GB的磁盘访问
#[repr(C, packed)]
struct DiskAddressPacket {
    /// 包大小(固定为16字节)
    size: u8,
    /// 保留字段(必须为0)
    zero: u8,
    /// 要读取的扇区数量
    sectors: u16,
    /// 内存缓冲区偏移地址
    offset: u16,
    /// 内存缓冲区段地址
    segment: u16,
    /// 起始LBA地址
    lba: u64,
}

/// 磁盘访问结构体
/// 
/// 管理磁盘访问的状态和操作
pub struct Disk {
    /// 当前LBA地址
    lba: u64,
    /// 内存缓冲区地址
    buffer: u16,
}

// ============================================================================
// 磁盘访问实现
// ============================================================================

impl Disk {
    /// 初始化磁盘访问器
    /// 
    /// # 参数
    /// * `lba` - 起始LBA地址
    /// * `buffer` - 内存缓冲区地址
    pub fn init(&mut self, lba: u64, buffer: u16) {
        self.lba = lba;
        self.buffer = buffer;
    }

    /// 读取单个扇区
    /// 
    /// 使用BIOS INT 13h扩展功能读取一个扇区到缓冲区
    pub fn read_sector(&self) {
        // 构造磁盘地址包
        let dap = DiskAddressPacket {
            size: size_of::<DiskAddressPacket>() as u8,
            zero: 0,
            sectors: 1,
            offset: self.buffer,
            segment: 0x0000,
            lba: self.lba,
        };

        let dap_address = &dap as *const DiskAddressPacket;

        // 调用BIOS INT 13h扩展功能
        unsafe {
            core::arch::asm!(
                // 保存SI寄存器
                "mov {1:x}, si",
                // 设置SI为DAP地址
                "mov si, {0:x}",
                // 调用BIOS中断
                "int 0x13",
                // 检查错误标志
                "jc fail",
                // 恢复SI寄存器
                "mov si, {1:x}",
                in(reg) dap_address as u16,
                out(reg) _,
                in("ax") 0x4200u16,  // AH=0x42 (扩展读取)
                in("dx") 0x0080u16,  // DL=0x80 (第一个硬盘)
            );
        }
    }

    /// 读取多个扇区到指定内存位置
    /// 
    /// # 参数
    /// * `sectors` - 要读取的扇区数量
    /// * `target` - 目标内存地址
    pub fn read_sectors(&mut self, sectors: u16, target: u32) {
        let mut sectors_left = sectors;
        let mut current_target = target;

        // 逐个扇区读取并传输
        while sectors_left > 0 {
            // 读取当前扇区到缓冲区
            self.read_sector();
            
            // 将缓冲区数据复制到目标位置
            let mut byte_address = self.buffer;
            for _byte_index in 0..SECTOR_SIZE {
                unsafe {
                    let mut byte: u8;
                    // 从缓冲区读取字节
                    core::arch::asm!(
                        "mov {0}, [{1:e}]", 
                        out(reg_byte) byte, 
                        in(reg) byte_address
                    );
                    // 写入目标位置
                    core::arch::asm!(
                        "mov [{0:e}], {1}", 
                        in(reg) current_target, 
                        in(reg_byte) byte
                    );
                }
                current_target += 1;
                byte_address += 1;
            }
            
            // 移动到下一个扇区
            self.lba += 1;
            sectors_left -= 1;
        }
    }
}