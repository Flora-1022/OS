/*
 * ========================================
 * FloraOS Kernel: Memory Allocator
 * ========================================
 * Purpose:  Dynamic memory allocation using linked list approach
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

use alloc::alloc::{GlobalAlloc, Layout};
use core::ptr;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicPtr, Ordering};

/// 内存块结构体，用于管理空闲内存
#[derive(Copy, Clone, Debug)]
struct Block {
    /// 内存块大小（字节）
    size: usize,
    /// 指向下一个空闲块的指针
    next: Option<NonNull<Block>>,
}

/// 内存分配器，使用链表管理空闲内存块
pub struct Allocator {
    /// 空闲内存块链表的头指针（原子操作确保线程安全）
    head: AtomicPtr<Block>,
}

impl Allocator {
    /// 创建新的内存分配器实例
    pub const fn new() -> Self {
        Self {
            head: AtomicPtr::new(ptr::null_mut())
        }
    }

    /// 初始化内存分配器
    /// 
    /// # Arguments
    /// * `heap_start` - 堆内存起始地址
    /// * `heap_size` - 堆内存总大小
    /// 
    /// # Safety
    /// 调用者必须确保 `heap_start` 指向有效的内存区域
    #[allow(dead_code)]
    pub unsafe fn init(&self, heap_start: usize, heap_size: usize) {
        // 构造初始内存块
        let initial_block = Block {
            size: heap_size,
            next: None,
        };
        
        // 将内存块写入堆起始位置
        let block_ptr = heap_start as *mut Block;
        ptr::write(block_ptr, initial_block);
        
        // 更新链表头指针
        self.head.store(block_ptr, Ordering::SeqCst);
    }
}

unsafe impl GlobalAlloc for Allocator {
    /// 分配指定布局的内存
    /// 
    /// # Arguments
    /// * `layout` - 内存布局要求
    /// 
    /// # Returns
    /// * 成功时返回分配的内存指针
    /// * 失败时返回空指针
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let required_size = layout.size().max(layout.align());
        let mut current_ptr = self.head.load(Ordering::SeqCst);
        
        // 遍历空闲内存块链表
        while !current_ptr.is_null() {
            let current_block = &mut *current_ptr;
            
            // 检查当前块是否满足大小要求
            if current_block.size >= required_size {
                // 从链表中移除当前块
                let next_ptr = current_block.next
                    .map_or(ptr::null_mut(), |next| next.as_ptr());
                self.head.store(next_ptr, Ordering::SeqCst);
                
                lib::println!("[DEBUG] Memory allocator: allocated {} bytes at {:p}", 
                             required_size, current_ptr);
                return current_ptr as *mut u8;
            }
            
            // 移动到下一个空闲块
            current_ptr = current_block.next
                .map_or(ptr::null_mut(), |next| next.as_ptr());
        }
        
        // 没有找到合适的内存块
        ptr::null_mut()
    }

    /// 释放之前分配的内存
    /// 
    /// # Arguments
    /// * `ptr` - 要释放的内存指针
    /// * `layout` - 内存的原始布局信息
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // 构造新的空闲内存块
        let freed_block = Block {
            size: layout.size(),
            next: None,
        };
        
        // 获取当前链表头
        let current_head = self.head.load(Ordering::SeqCst);
        
        // 将新块插入到链表头部
        let new_block_ptr = ptr as *mut Block;
        ptr::write(new_block_ptr, freed_block);
        
        // 更新新块的next指针指向原链表头
        let new_block = &mut *new_block_ptr;
        new_block.next = NonNull::new(current_head);
        
        // 更新链表头指针
        self.head.store(new_block_ptr, Ordering::SeqCst);
    }
}