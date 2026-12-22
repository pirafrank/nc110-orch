# Bare-Metal Rust & Networking Concepts

## `no_std` & `alloc`

* Without an OS, Rust's `std` (threads, files, sockets, OS allocator) is unavailable.
* `core` provides primitives and formatting; `alloc` provides `Vec`, `String`, and `Box` as soon as you register a `#[global_allocator]` backed by your kernel heap.

## Interrupts, PIC & Timers

* Hardware devices signal the CPU via IRQs routed through the legacy **8259 PIC** (remapped to vectors `0x20–0x2F` so they don't collide with CPU exceptions `0x00–0x1F`).
* Every timer tick increments a global `AtomicU64` millisecond counter used by `smoltcp` for retransmissions, ARP expiry, and heartbeat intervals.

## PCI Enumeration & DMA Rings

* PCI devices are discovered by writing `(bus, device, function, offset)` to I/O port `0xCF8` and reading `0xCFC`.
* The NIC's **BAR (Base Address Register)** gives you either its I/O port base or MMIO address.
* **DMA (Direct Memory Access):** Instead of the CPU copying bytes one-by-one, you give the NIC a ring of buffer pointers in RAM. The NIC writes incoming packets directly into RAM and raises an IRQ; your poll loop hands the slice straight to `smoltcp`.

## Why `smoltcp`?

* `smoltcp` is a pure-Rust, zero-OS, event-driven TCP/IP stack.
* You only implement two methods for your NIC driver (`receive()` and `transmit()`), and `smoltcp` handles Ethernet frames, ARP, IPv4, DHCP, ICMP, and TCP state machines.
* Calling `iface.poll(timestamp, &mut device, &mut sockets)` in your main loop drives all networking without needing threads.

## Framebuffer Rendering

The bootloader hands the kernel a linear framebuffer (`bootloader_api::info::FrameBuffer`) with width, height, stride, bytes per pixel, and a pixel format (`Rgb`, `Bgr`, `U8`, or bit-position `Unknown`). The kernel writes pixels directly into `buffer_mut()`; no GPU driver is required.

## Debugging Workflow

* **QEMU Triple-Faults:** Always attach `-serial stdio -no-reboot -d int,cpu_reset` so you can see the exact exception vector and faulting instruction pointer (`RIP`) before the CPU resets.
* **NC110 Bring-Up:** Since there is no serial port exposed on the NC110 chassis, always mirror critical logs and panic messages to the **VBE framebuffer console** so errors stay readable on the 10.1" screen.
