# System Architecture

## Boot & Execution Pipeline

```text
[Legacy BIOS / MBR]
        │
        ▼
[bootloader crate (BIOS stage)]
  - Switches CPU: 16-bit Real → 32-bit Protected → 64-bit Long Mode
  - Sets up identity/offset physical memory mapping
  - Queries VBE linear framebuffer
  - Reads BIOS memory map (E820)
        │
        ▼
[nc110-kernel: kernel_main()]
  ├── serial.rs        (COM1 0x3F8 early debug logs)
  ├── memory.rs        (Frame allocator + kernel heap)          [Phase 1]
  ├── interrupts.rs    (GDT/TSS, IDT, PIC, PIT/TSC timer)       [Phase 1]
  ├── console.rs       (VBE framebuffer status dashboard)       [Phase 0 banner, Phase 2 font console]
  ├── pci.rs           (Enumerate PCI bus, locate NIC BARs)     [Phase 2]
  ├── drivers/
  │     ├── ps2.rs     (Local command input)                    [Phase 2]
  │     └── rtl810x.rs (TX/RX DMA descriptor rings)             [Phase 5]
  ├── net.rs           (smoltcp TCP/IP stack + DHCP/static IP)  [Phase 3]
  └── orchestrator.rs  (herdr / pi agent dispatch & heartbeat)  [Phase 4]
```

The `runner` crate is a host-side helper that builds the kernel for
`x86_64-unknown-none`, packages the BIOS disk image with
`bootloader::BiosBoot`, and launches QEMU.

## Memory Layout (2 GB RAM)

* `0x0000_0000_0000_0000 – ...`: Kernel ELF segments (`.text`, `.rodata`, `.data`, `.bss`).
* Physical memory offset mapping (managed by `bootloader_api`; Phase 0 requests `Mapping::Dynamic`).
* Kernel heap: **32 MiB** initial reservation (Phase 1, expandable given 2 GB RAM).
* DMA buffers: Page-aligned, physically contiguous frames for NIC RX/TX descriptor rings.

## Control Plane (`herdr` / `pi`)

* The NC110 acts strictly as a **stateless/light-state orchestrator**:
  * Heavy agent execution logs stay on the target runners.
  * The NC110 maintains only: runner registry, active task table, heartbeat timestamps, and a small rolling dispatch log rendered on the `1024×600` LCD.
* Framing: Length-prefixed JSON or compact binary frames over persistent TCP connections (or mTLS/bastion proxy).
