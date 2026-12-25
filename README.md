# Winhack

Winhack is an independent, modular desktop shell for Windows 10, written in Rust.

The project is being built as a replacement shell experience—not as a replacement or deletion of Windows system files. The initial development builds run as a normal application so the desktop, dock, launcher, explorer and recovery path can be tested before any logon-shell integration is enabled.

## First milestone

- Oxid-inspired bottom dock, without Liquid Glass effects.
- Dynamic Island-style status surface.
- Integrated file explorer.
- Application launcher.
- Basic Winhack settings.
- Desktop surface with wallpaper and icon management planned as first-class modules.
- Modular boundaries so additional applications can be added independently.

## Safety principles

- Never delete, rename, patch or overwrite `explorer.exe`.
- Do not change the Windows logon shell during normal builds or CI.
- Test the complete interface as a regular app before offering an opt-in shell installer.
- Any future shell switch must save the previous configuration and provide a tested rollback path.
- The standalone executable must remain usable without administrator privileges.

## Architecture

```text
src/
  main.rs
  app.rs
  filesystem.rs
  navigation.rs
  shell/
    mod.rs          Shell state and composition
    desktop.rs      Desktop surface and wallpaper/icon boundary
    dock.rs         Oxid-inspired dock (no glass dependency)
    island.rs       Dynamic Island surface
    launcher.rs     Application launcher boundary
    settings.rs     User preferences and shell mode boundary
```

The current explorer is retained as the first functional application while the shell modules are introduced incrementally. WinRust is a reference source for selected ideas and modules; this repository remains an independent implementation.

## Build (Windows 10 x64)

Install Rust stable with the MSVC toolchain:

```powershell
cargo run --release
cargo test --all-targets
cargo build --release
```

The executable is written to `target\release\winhack.exe`.

## Shell activation status

Shell replacement is intentionally **not enabled yet**. Windows 10 Pro does not provide the same managed Shell Launcher feature available in selected Enterprise/IoT editions. Winhack will first ship as a reversible standalone preview. A later opt-in installer will be designed around a per-user, backed-up configuration and a recovery procedure; it will never remove Windows Explorer.
