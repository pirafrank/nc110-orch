//! COM1 (16550 UART) early boot logging.

use core::fmt;
use uart_16550::SerialPort;

/// I/O port base of COM1.
pub const COM1: u16 = 0x3F8;

/// Initializes COM1 and returns a writer for boot logs.
pub fn init() -> SerialPort {
    // SAFETY: 0x3F8 is the standard COM1 port on x86 systems.
    let mut port = unsafe { SerialPort::new(COM1) };
    port.init();
    port
}

/// Creates a COM1 writer without re-initializing the UART.
///
/// Used by the panic handler, which may run before `init()` or while the
/// primary writer is unavailable.
pub fn raw() -> SerialPort {
    // SAFETY: 0x3F8 is the standard COM1 port on x86 systems.
    unsafe { SerialPort::new(COM1) }
}

/// Writes a single line to COM1, ignoring formatting or I/O errors.
pub fn log_line(args: fmt::Arguments<'_>) {
    let mut port = raw();
    let _ = fmt::write(&mut port, args);
    let _ = fmt::write(&mut port, format_args!("\n"));
}
