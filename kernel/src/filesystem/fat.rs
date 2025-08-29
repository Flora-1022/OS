//! FloraOS Kernel: FAT File System
//! 
//! 实现FAT12/16/32文件系统，提供基本的文件和目录管理功能。
//! 
//! 开发者: Hongye Fang
//! 许可证: MIT License

use crate::drivers::disk::DISK;
use lib::mutex::Mutex;
use core::mem::size_of;

/// 目录项数量
const ENTRY_COUNT: usize = 512;
/// FAT起始扇区
const FAT_START: u16 = 36864;
/// FAT表大小
const FAT_SIZE: usize = 256;

/// 全局FAT文件系统驱动实例
pub static mut FAT: Mutex<FatDriver> = Mutex::new(FatDriver {
    header: NULL_HEADER,
    entries: [NULL_ENTRY; ENTRY_COUNT],
    table: [0; FAT_SIZE],
    buffer: [0; 2048],
});

/// FAT引导扇区头部结构
#[derive(Copy, Clone, Debug)]
#[repr(C, packed)]
pub struct Header {
    /// 引导跳转指令
    boot_jump_instructions: [u8; 3],
    /// OEM标识符
    oem_identifier: [u8; 8],
    /// 每扇区字节数
    bytes_per_sector: u16,
    /// 每簇扇区数
    sectors_per_cluster: u8,
    /// 保留扇区数
    reserved_sectors: u16,
    /// FAT表数量
    fat_count: u8,
    /// 根目录项数量
    dir_entries_count: u16,
    /// 总扇区数
    total_sectors: u16,
    /// 媒体描述符类型
    media_descriptor_type: u8,
    /// 每FAT扇区数
    sectors_per_fat: u16,
    /// 每磁道扇区数
    sectors_per_track: u16,
    /// 磁头数
    heads: u16,
    /// 隐藏扇区数
    hidden_sectors: u32,
    /// 大扇区数
    large_sector_count: u32,
    /// 驱动器号
    drive_number: u8,
    /// 保留字段
    reserved: u8,
    /// 签名
    signature: u8,
    /// 卷ID
    volume_id: u32,
    /// 卷标签
    volume_label: [u8; 11],
    /// 系统ID
    system_id: [u8; 8],
    /// 填充零
    zero: [u8; 460],
}

/// 空的Header结构体实例
static NULL_HEADER: Header = Header {
    boot_jump_instructions: [0; 3],
    oem_identifier: [0; 8],
    bytes_per_sector: 0,
    sectors_per_cluster: 0,
    reserved_sectors: 0,
    fat_count: 0,
    dir_entries_count: 0,
    total_sectors: 0,
    media_descriptor_type: 0,
    sectors_per_fat: 0,
    sectors_per_track: 0,
    heads: 0,
    hidden_sectors: 0,
    large_sector_count: 0,
    drive_number: 0,
    reserved: 0,
    signature: 0,
    volume_id: 0,
    volume_label: [0; 11],
    system_id: [0; 8],
    zero: [0; 460],
};

/// FAT目录项结构
#[derive(Copy, Clone, Debug)]
#[repr(C, packed)]
pub struct Entry {
    /// 文件名（8.3格式）
    pub name: [u8; 11],
    /// 文件属性
    attributes: u8,
    /// 保留字段
    reserved: u8,
    /// 创建时间（百分之一秒）
    created_time_tenths: u8,
    /// 创建时间
    created_time: u16,
    /// 创建日期
    created_date: u16,
    /// 访问日期
    accessed_date: u16,
    /// 起始簇号（高16位）
    first_cluster_high: u16,
    /// 修改时间
    modified_time: u16,
    /// 修改日期
    modified_date: u16,
    /// 起始簇号（低16位）
    first_cluster_low: u16,
    /// 文件大小
    size: u32,
}

/// 空的Entry结构体实例
static NULL_ENTRY: Entry = Entry {
    name: [0; 11],
    attributes: 0,
    reserved: 0,
    created_time_tenths: 0,
    created_time: 0,
    created_date: 0,
    accessed_date: 0,
    first_cluster_high: 0,
    modified_time: 0,
    modified_date: 0,
    first_cluster_low: 0,
    size: 0,
};

/// FAT文件系统驱动主结构
#[derive(Copy, Clone, Debug)]
pub struct FatDriver {
    /// FAT引导扇区头部
    pub header: Header,
    /// 目录项数组
    pub entries: [Entry; ENTRY_COUNT],
    /// FAT表
    pub table: [u16; FAT_SIZE],
    /// 文件读取缓冲区
    pub buffer: [u8; 2048],
}

impl FatDriver {
    /// 加载FAT引导扇区头部
    pub fn load_header(&mut self) {
        let target: *mut Header = &mut self.header as *mut Header;
        let lba: u64 = FAT_START as u64;
        let sectors: u16 = 1;
        
        unsafe {
            DISK.read(target, lba, sectors);
        }
    }

    /// 加载根目录项
    pub fn load_entries(&mut self) {
        let target: *mut Entry = &mut self.entries as *mut Entry;
        let entry_size: u16 = size_of::<Entry>() as u16;
        let lba: u64 = FAT_START as u64 + 
            (self.header.reserved_sectors + 
             self.header.sectors_per_fat * self.header.fat_count as u16) as u64;
        let size: u16 = entry_size * self.header.dir_entries_count;
        let sectors: u16 = size / self.header.bytes_per_sector;
        
        unsafe {
            DISK.read(target, lba, sectors);
        }
    }

    /// 列出所有文件条目
    pub fn list_entries(&self) {
        lib::println!("Filename     Size");
        
        for i in 0..ENTRY_COUNT {
            if self.entries[i].name[0] != 0 {
                // 打印文件名
                for c in self.entries[i].name {
                    lib::print!("{}", c as char);
                }
                
                let size = self.entries[i].size;
                lib::println!("  {} bytes", size);
            }
        }
    }

    /// 加载FAT表
    pub fn load_table(&mut self) {
        let target: *mut u16 = &mut self.table as *mut u16;
        let lba: u64 = FAT_START as u64 + self.header.reserved_sectors as u64;
        let sectors: u16 = 1;
        
        unsafe {
            DISK.read(target, lba, sectors);
        }
    }

    /// 将文件读取到内部缓冲区
    pub fn read_file_to_buffer(&self, entry: &Entry) {
        let target: *mut u8 = self.buffer.as_ptr() as *mut u8;
        let data_lba: u64 = FAT_START as u64 + 
            (self.header.reserved_sectors + 
             self.header.sectors_per_fat * self.header.fat_count as u16 + 32) as u64;
        let lba: u64 = data_lba + 
            ((entry.first_cluster_low - 2) * self.header.sectors_per_cluster as u16) as u64;
        let sectors: u16 = self.header.sectors_per_cluster as u16;
        
        unsafe {
            DISK.read(target, lba, sectors);
        }
    }

    /// 将文件读取到指定目标地址
    pub fn read_file_to_target(&self, entry: &Entry, target: *mut u32) {
        let mut next_cluster: u16 = entry.first_cluster_low;
        let mut current_target: *mut u32 = target;
        
        loop {
            let data_lba: u64 = FAT_START as u64 + 
                (self.header.reserved_sectors + 
                 self.header.sectors_per_fat * self.header.fat_count as u16 + 32) as u64;
            let lba: u64 = data_lba + 
                ((next_cluster - 2) * self.header.sectors_per_cluster as u16) as u64;
            let sectors: u16 = self.header.sectors_per_cluster as u16;
            
            unsafe {
                DISK.read(current_target, lba, sectors);
            }
            
            // 获取下一个簇号
            next_cluster = self.table[next_cluster as usize];
            
            unsafe {
                let cluster_size: u16 = self.header.sectors_per_cluster as u16 * 
                    self.header.bytes_per_sector;
                current_target = current_target.byte_add(cluster_size as usize);
            }
            
            // 检查是否到达文件末尾
            if next_cluster == 0xFFFF {
                break;
            }
        }
    }

    /// 根据文件名搜索文件
    pub fn search_file(&self, name: &[char]) -> &Entry {
        for entry in self.entries.iter() {
            let mut found: bool = true;
            let mut i: usize = 0;
            
            for n in name {
                let mut c: char = n.clone();
                
                // 转换为大写进行比较
                if c.is_ascii_lowercase() {
                    c = c.to_ascii_uppercase();
                }
                
                if (c != entry.name[i] as char) && (name[i] != '\0') {
                    found = false;
                }
                i += 1;
            }
            
            if found {
                return entry;
            }
        }
        
        &NULL_ENTRY
    }
}