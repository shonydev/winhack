# Windhack

Windhack is an independent, modular Windows file manager written in Rust.

The repository starts with a deliberately small foundation rather than importing the full WinRust workspace. The first milestone focuses on reliable folder navigation and a clear separation between the UI, filesystem access, and navigation state.

## Current scope

- Browse folders and files.
- Navigate back, forward, and to the parent folder.
- Enter a path directly and refresh the current folder.
- Open files with their default Windows application.
- Sort folders before files and display basic metadata.

## Architecture

```text
src/
  main.rs        Application entry point
  app.rs         egui interface and user interaction
  filesystem.rs Directory reading and file metadata
  navigation.rs Back/forward history
```

The UI is built with [egui](https://github.com/emilk/egui) through eframe. Filesystem operations use Rust's standard library. These boundaries are intentional: future features such as tabs, search, file operations, previews, and Windows shell integration can be added as separate modules.

## Build on Windows 10/11 (x64)

Install Rust stable with the MSVC toolchain, then run:

```powershell
cargo run --release
```

Build an executable:

```powershell
cargo build --release
```

The executable is written to `target\release\windhack.exe`.

## Development

```powershell
cargo fmt --check
cargo test
cargo check
```

CI checks formatting, tests, and a Windows x64 build.

## Project direction

Windhack is being developed as its own project. WinRust is used as a reference for the desired Windows file-manager experience, not as a workspace to copy wholesale. The original WinRust repository remains unchanged.
