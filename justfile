# List available recipes.
[private]
default:
    @just --list

# Build the bare-metal kernel and target/bios.img (debug).
build:
    cargo run -p runner -- --build-only

# Build the bare-metal kernel and target/bios.img (release).
build-release:
    cargo run -p runner -- --build-only --release

# Build and boot target/bios.img in QEMU.
run:
    cargo run -p runner

# Build the release kernel and boot it in QEMU.
run-release:
    cargo run -p runner -- --release

# Compile only the bare-metal kernel.
[working-directory('kernel')]
kernel:
    cargo build

# Format the workspace.
fmt:
    cargo fmt --all

# Verify formatting without modifying files.
fmt-check:
    cargo fmt --all -- --check

# Lint the host runner.
clippy-runner:
    cargo clippy -p runner -- -D warnings

# Lint the bare-metal kernel.
[working-directory('kernel')]
clippy-kernel:
    cargo clippy -- -D warnings

# Lint all workspace crates, denying warnings.
clippy: clippy-runner clippy-kernel

# Run formatting, lint, and image build checks.
check: fmt-check clippy build

# Remove build artifacts (target/).
clean:
    cargo clean
