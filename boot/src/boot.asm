/*
 * ========================================
 * FloraOS Boot: Assembly Entry Point
 * ========================================
 * Purpose:  Low-level boot code
 * Developer: Hongye Fang
 * License:  MIT License
 * ========================================
 */

.section .boot, "awx"
.global _start
.code16

_start:
    cli

    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov fs, ax
    mov gs, ax

    cld
    mov sp, 0x7c00

    call main

spin:
    hlt
    jmp spin