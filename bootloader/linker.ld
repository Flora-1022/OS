/*
 * ========================================
 * FloraOS Bootloader: Linker Script
 * ========================================
 * Purpose:  Bootloader memory layout
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

/* 程序入口点 */
ENTRY(_start)

/* 段定义 */
SECTIONS {
    /* 设置起始地址: MBR(0x7C00) + 512字节 */
    . = 0X7C00 + 512;

    /* 记录引导程序起始位置 */
    _bootloader_start = .;

    /* 启动代码段 - 必须放在最前面 */
    .start : {
        *(.start)
    }

    /* 代码段 - 包含所有可执行代码 */
    .text : {
        *(.text .text.*)
    }

    /* 未初始化数据段 - 运行时清零 */
    .bss : {
        *(.bss .bss.*)
    }

    /* 只读数据段 - 常量数据 */
    .rodata : {
        *(.rodata .rodata.*)
    }

    /* 已初始化数据段 - 全局变量 */
    .data : {
        *(.data .data.*)
    }

    /* 异常处理框架 - 调试信息 */
    .eh_frame : {
        *(.eh_frame .eh_frame.*)
    }

    /* 异常处理框架头 - 调试信息索引 */
    .eh_frame_hdr : {
        *(.eh_frame_hdr .eh_frame_hdr.*)
    }

    /* 设置结束标记位置: 引导程序起始 + 32KB - 2字节 */
    . = _bootloader_start + 0X8000 - 2;

    /* 结束标记 - 用于验证引导程序完整性 */
    .end_marker : {
        SHORT(0XDEAD)  /* 魔数: 0xDEAD */
    }
}