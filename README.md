# FloraOS - 用Rust编写的操作系统

## 项目简介

FloraOS是一个用Rust语言编写的操作系统项目，旨在学习和实践操作系统开发的核心概念。

## 项目结构

```
FloraOS/
├── apps/           # 用户应用程序
│   ├── calculator/     # 计算器应用
│   ├── guess_number/   # 猜数字游戏
│   ├── hanoi/          # 汉诺塔游戏
│   └── text_display/   # 文本显示应用
├── boot/           # 引导程序
├── bootloader/     # 引导加载器
├── kernel/         # 内核
│   ├── drivers/        # 设备驱动程序
│   ├── filesystem/     # 文件系统
│   ├── interrupts/     # 中断处理
│   ├── memory/         # 内存管理
│   ├── multitasking/   # 多任务处理
│   ├── shell/          # 命令行shell
│   └── syscalls/       # 系统调用
├── lib/            # 公共库
└── files/          # 系统文件
```

## 特性

- 🦀 使用Rust语言编写，保证内存安全
- 🖥️ 完整的操作系统架构
- 📱 多个用户应用程序
- 🔧 模块化设计
- 📚 适合学习操作系统原理

## 构建要求

- Rust工具链
- x86_64架构支持
- QEMU（用于测试）

## 快速开始

1. 克隆仓库：

2. 构建项目：
```bash
make build
```

3. 运行（需要QEMU）：
```bash
make run
```


## 许可证

本项目采用MIT许可证。
