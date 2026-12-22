#![no_std]
#![no_main]

use bootloader_api::{entry_point, BootInfo, BootloaderConfig};
use core::fmt::Write;
use core::panic::PanicInfo;

mod console;
mod serial;

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(bootloader_api::config::Mapping::Dynamic);
    config
};

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    let mut port = serial::init();
    let _ = writeln!(port, "[nc110-orch] nc110-orch booted in 64-bit long mode!");

    match boot_info.framebuffer.as_mut() {
        Some(fb) => {
            let info = fb.info();
            let _ = writeln!(
                port,
                "[nc110-orch] framebuffer: {}x{} ({:?}), stride {} px, {} bpp",
                info.width, info.height, info.pixel_format, info.stride, info.bytes_per_pixel
            );
            console::draw_banner(fb);
            let _ = writeln!(port, "[nc110-orch] boot banner drawn");
        }
        None => {
            let _ = writeln!(port, "[nc110-orch] no framebuffer provided by bootloader");
        }
    }

    let _ = writeln!(port, "[nc110-orch] phase 0 ok; halting");

    // TODO Phase 1: init GDT, IDT, PIC, PIT, heap allocator
    // TODO Phase 2: scan PCI bus, init PS/2 keyboard
    // TODO Phase 3: init rtl8139 (QEMU) or rtl810x (NC110) + smoltcp
    // TODO Phase 4: enter herdr/pi orchestration poll loop
    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial::log_line(format_args!("[PANIC] {}", info));
    loop {
        x86_64::instructions::hlt();
    }
}
