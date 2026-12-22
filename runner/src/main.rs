//! Phase 0 helper: builds the bare-metal kernel, packages a BIOS disk image,
//! and optionally launches it in QEMU.

use std::env;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

const KERNEL_TARGET: &str = "x86_64-unknown-none";
const KERNEL_PACKAGE: &str = "nc110-kernel";

struct Options {
    build_only: bool,
    release: bool,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("runner: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let options = parse_args()?;
    let workspace_root = workspace_root()?;
    let kernel_dir = workspace_root.join("kernel");
    let target_dir = workspace_root.join("target");

    build_kernel(&kernel_dir, options.release)?;

    let profile_dir = if options.release { "release" } else { "debug" };
    let kernel_bin = find_kernel_binary(&target_dir, profile_dir)?;
    println!("runner: kernel binary: {}", kernel_bin.display());

    let image_path = target_dir.join("bios.img");
    if let Some(parent) = image_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    bootloader::BiosBoot::new(&kernel_bin).create_disk_image(&image_path)?;
    println!("runner: BIOS disk image: {}", image_path.display());

    if options.build_only {
        return Ok(());
    }

    run_qemu(&image_path)
}

fn parse_args() -> Result<Options, Box<dyn Error>> {
    let mut options = Options {
        build_only: false,
        release: false,
    };

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--build-only" => options.build_only = true,
            "--release" => options.release = true,
            "--help" | "-h" => {
                println!(
                    "Usage: runner [--build-only] [--release]\n\n\
                     Without --build-only, builds target/bios.img and boots it in QEMU.\n\
                     Set QEMU_SYSTEM_X86_64 to override the QEMU binary."
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }

    Ok(options)
}

fn workspace_root() -> Result<PathBuf, Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "runner crate has no workspace parent".into())
}

fn build_kernel(kernel_dir: &Path, release: bool) -> Result<(), Box<dyn Error>> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    // Run from `kernel/` so its `.cargo/config.toml` (target + build-std) applies.
    cmd.current_dir(kernel_dir);
    cmd.args(["build", "--manifest-path"]);
    cmd.arg(kernel_dir.join("Cargo.toml"));
    if release {
        cmd.arg("--release");
    }
    // The bootloader crate's build script shells out to `cargo install`; make
    // sure those nested builds resolve the same nightly toolchain.
    cmd.env("RUSTUP_TOOLCHAIN", "nightly");

    let status = cmd.status()?;
    if !status.success() {
        return Err(format!("kernel build failed with status {status}").into());
    }
    Ok(())
}

fn find_kernel_binary(target_dir: &Path, profile: &str) -> Result<PathBuf, Box<dyn Error>> {
    let out_dir = target_dir.join(KERNEL_TARGET).join(profile);
    for candidate in [
        out_dir.join(KERNEL_PACKAGE),
        out_dir.join(format!("{KERNEL_PACKAGE}.exe")),
    ] {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "kernel binary not found under {} (expected {KERNEL_PACKAGE})",
        out_dir.display()
    )
    .into())
}

fn qemu_program() -> String {
    if let Ok(path) = env::var("QEMU_SYSTEM_X86_64") {
        return path;
    }
    #[cfg(windows)]
    {
        // The winget installer does not refresh PATH for already-open shells.
        let default = Path::new(r"C:\Program Files\qemu\qemu-system-x86_64.exe");
        if default.is_file() {
            return default.to_string_lossy().into_owned();
        }
    }
    "qemu-system-x86_64".into()
}

fn run_qemu(image_path: &Path) -> Result<(), Box<dyn Error>> {
    let qemu = qemu_program();
    // Forward slashes avoid backslash-escaping issues in QEMU's option parser.
    let image = image_path.to_string_lossy().replace('\\', "/");
    let drive = format!("format=raw,file={image}");

    let mut cmd = Command::new(&qemu);
    cmd.args([
        "-m",
        "2048",
        "-smp",
        "1",
        "-drive",
        &drive,
        "-serial",
        "stdio",
        "-netdev",
        "user,id=net0,hostfwd=tcp::8080-:8080",
        "-device",
        "rtl8139,netdev=net0",
    ]);

    println!("runner: launching {qemu}");
    let status = cmd.status().map_err(|err| {
        format!(
            "failed to launch {qemu}: {err}\n\
             Install QEMU for Windows and ensure it is on PATH, or set QEMU_SYSTEM_X86_64."
        )
    })?;
    if !status.success() {
        return Err(format!("QEMU exited with status {status}").into());
    }
    Ok(())
}
