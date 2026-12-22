# nc110-orch

Bare-metal Rust appliance OS for the **Samsung NC110** (Intel Atom N455/N550/N570, 2 GB DDR3, Legacy BIOS), intended to orchestrate remote `herdr` / `pi` agents and runners.

See [docs/architecture.md](docs/architecture.md) and [docs/dev-concepts.md](docs/dev-concepts.md) for background.

## Current state: Phase 0

- Cargo workspace (`kernel` + `runner`), nightly toolchain pinned in `rust-toolchain.toml`.
- `nc110-kernel` is a `no_std` bare-metal x86_64 kernel built with `bootloader_api` 0.11.
- Boots in QEMU from a BIOS MBR disk image (`target/bios.img`).
- Prints `nc110-orch booted` and framebuffer diagnostics to COM1 (`-serial stdio`).
- Paints a solid boot banner on the VBE linear framebuffer.

## Prerequisites (Windows 11)

1. **Rust nightly** (rustup):
   ```powershell
   rustup toolchain install nightly --profile minimal
   rustup component add rustc cargo rust-src llvm-tools-preview --toolchain nightly
   rustup target add x86_64-pc-windows-msvc x86_64-unknown-none --toolchain nightly
   ```
   `x86_64-pc-windows-msvc` is the host std required for the `runner` binary; `rust-src` is needed for `-Z build-std` in the kernel.
2. **QEMU for Windows:**
   ```powershell
   winget install SoftwareFreedomConservancy.QEMU
   ```
   Verify with `qemu-system-x86_64 --version` (open a new shell so `PATH` picks up `C:\Program Files\qemu`). The runner also falls back to `C:\Program Files\qemu\qemu-system-x86_64.exe` if it is not on `PATH`; override with `QEMU_SYSTEM_X86_64`.
3. **USB flashing tool (for real NC110):** Rufus (`winget install Rufus.Rufus`) in **DD Image** mode, or balenaEtcher.

## Build & Run in QEMU

With [just](https://just.systems/) (run `just` to list recipes):

```powershell
just build   # build kernel + target/bios.img
just run     # build and launch QEMU
just check   # fmt + clippy + image build
just clean   # remove target/
```

Equivalent raw Cargo commands:

```powershell
# Build kernel + target/bios.img only
cargo run -p runner -- --build-only

# Build and launch QEMU (2 GB RAM, 1 CPU, serial on stdio, RTL8139 NIC)
cargo run -p runner
```

The runner's QEMU invocation matches the hand-written equivalent:

```powershell
qemu-system-x86_64 `
  -m 2048 `
  -smp 1 `
  -drive format=raw,file=target/bios.img `
  -serial stdio `
  -netdev user,id=net0,hostfwd=tcp::8080-:8080 `
  -device rtl8139,netdev=net0
```

Expected serial output ends with:

```text
[nc110-orch] nc110-orch booted in 64-bit long mode!
[nc110-orch] framebuffer: 1280x720 (Bgr), stride 1280 px, 3 bpp
[nc110-orch] boot banner drawn
[nc110-orch] phase 0 ok; halting
```

*Tip:* Use `-d int,cpu_reset -no-reboot` if you are debugging a triple fault during IDT/paging bring-up.

## Deploying to the Samsung NC110 via USB Thumb Drive

1. Insert a USB thumb drive (1 GB+).
2. Open **Rufus**, select `target/bios.img`, choose **Write in DD Image mode**, and flash it.
3. Plug the USB stick into the NC110, power on, and press **`F2`** (BIOS setup) to set **USB HDD** as the first boot device (or use **`Esc`/`F10`** boot menu depending on BIOS revision).
4. Once a SATA SSD arrives, the same `target/bios.img` can be written to it or kept on a recovery USB drive.

Phase 0 does not yet drive the NC110's Realtek RTL810xE NIC or PS/2 keyboard; those land in Phases 2/5.
