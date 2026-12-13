# Kindle (Rust)

![Rust](https://img.shields.io/badge/Rust-Edition%202024-000000?logo=rust&logoColor=white)
![Cargo](https://img.shields.io/badge/Cargo-1.85%2B-orange?logo=rust&logoColor=white)
![regex](https://img.shields.io/badge/regex-1.x-blue)
![Platform](https://img.shields.io/badge/Platform-Windows%20CLI%20(kindle.exe)-0078D6?logo=windows&logoColor=white)
![Parity](https://img.shields.io/badge/.NET%20Core%20%E2%86%92%20Rust-Exact%20Parity-brightgreen)

## Project Description

When you delete finished e-books (`.mobi` or `.azw3`) from a Kindle device, the Kindle often leaves behind orphaned `.sdr` sidecar metadata folders in its `Documents` directory. Over time, these leftover `.sdr` folders accumulate and clutter the device.

**Kindle** (`kindle.exe`) is a fast, standalone Rust command-line utility rewritten from the original .NET Core `Kindle` console application with **exact functional parity**. Given a directory listing saved as `Kindle.txt` in the current working directory, it:

1. Reads and cleans file/folder paths from `Kindle.txt` (stripping the leading `<Drive>:\Documents\` prefix and filtering out `Downloads`, `.cache`, and `dictionary` entries).
2. Separates book files (`.mobi` and `.azw3`) from metadata folders (`.sdr`, excluding `My Clippings.sdr`).
3. Matches each `.sdr` folder against available books—ignoring `_<GUID>` suffixes during comparison—and prints every orphaned `<folder>.sdr` entry to standard output so you can review or redirect them to a file (e.g., `kindle.exe > delete.txt`) for cleanup.

---

## Features & Technologies

- **Rust (Edition 2024) & Cargo** — Memory-safe, zero-runtime native Windows CLI (`kindle.exe`) with instant startup.
- **`regex` Crate (`regex = "1"`)** — Linear-time regular expression engine used to strip leading `<drive>:\Documents\` paths and remove `_<GUID>` suffixes during book-to-folder matching.
- **Rust Standard Library (`std::sync::LazyLock`, `std::borrow::Cow`, `std::fs`, `std::path`)**:
  - `LazyLock<Regex>` compiles regular expressions once at first use and reuses them across all lines.
  - `Cow<'_, str>` avoids unnecessary heap allocations when lines do not match the prefix pattern.
  - Byte-level BOM detection and lossy UTF-8 / UTF-16 decoding handle real-world Windows directory dumps reliably.
- **Built-in Unit Testing & Clippy** — Includes 11 unit tests across `file_processor` and `library_manager`, verified with `cargo test` and `cargo clippy --all-targets`.
- **Optimized Native Binary** — Release builds enable Link-Time Optimization (`lto = true`) and symbol stripping (`strip = true`) in `Cargo.toml`, producing a self-contained `kindle.exe`.

---

## Project Structure

```text
kindle-rust/
├── Cargo.toml               # Package manifest (name = "kindle", edition = "2024", release LTO/strip)
├── Cargo.lock               # Locked dependency graph (regex)
├── .gitignore               # Excludes /target build artifacts
├── README.md                # Project documentation
├── src/
│   ├── main.rs              # CLI entry point: resolves Kindle.txt and prints orphaned .sdr folders
│   ├── file_processor.rs    # BOM-aware file reader, blank-line filtering, and unit tests
│   └── library_manager.rs   # Cleaning, book/folder extraction, GUID normalization, and unit tests
└── target/
    └── release/
        └── kindle.exe       # Optimized standalone executable
```

---

## How to Compile and Run

### Prerequisites

- **Rust & Cargo** supporting **Edition 2024** (`rustc 1.85+`; built and verified with `rustc 1.87.0` and `cargo 1.87.0`).

### Compile & Test

Run the following commands from `d:\Projects\kindle-rust`:

```powershell
# Build debug binary
cargo build

# Build optimized release executable (outputs target\release\kindle.exe)
cargo build --release

# Run all unit tests
cargo test

# Run Clippy linter
cargo clippy --all-targets
```

### Run the Application

1. Connect your Kindle (for example on drive `L:`) and generate `Kindle.txt` from its `Documents` folder:

   ```cmd
   dir /s/b L:\Documents\*.* > Kindle.txt
   ```

2. Run `kindle.exe` from the directory containing `Kindle.txt` (or redirect output to `delete.txt`):

   ```cmd
   kindle.exe > delete.txt
   ```

   Or run directly through Cargo if `Kindle.txt` is in the repository root:

   ```powershell
   cargo run --release
   ```

#### Example

Given a `Kindle.txt` containing:

```text
L:\Documents\Aurora - Kim Stanley Robinson.azw3
L:\Documents\Aurora - Kim Stanley Robinson.sdr
L:\Documents\Songs From the Firefront_1dfee1b0-1951-49a3-ac24-96823a7a38d9.sdr
L:\Documents\My Clippings.sdr
```

Running `kindle.exe` prints:

```text
Songs From the Firefront_1dfee1b0-1951-49a3-ac24-96823a7a38d9.sdr
```

If `Kindle.txt` does not exist in the current working directory, `kindle.exe` exits with status `0` and prints:

```text
<current_directory>\Kindle.txt doesn't exist!
```

---

## Technical Highlights

- **Compile-Once Regexes with `LazyLock` and Zero-Copy `Cow<'_, str>`**:
  `DOCUMENTS_PREFIX_RE` (`^[A-Za-z]:\\Documents\\`) and `GUID_UNDERSCORE_RE` (`_[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}`) are initialized lazily once and reused across all lines. `strip_documents_prefix` returns `Cow<'_, str>`, borrowing unchanged lines without allocating.
- **Resilient BOM & Encoding Handling**:
  `file_processor::process_text_file` mirrors .NET's `File.ReadLines` by detecting and stripping UTF-8 (`EF BB BF`), UTF-16 LE (`FF FE`), and UTF-16 BE (`FE FF`) byte-order marks and decoding via `from_utf8_lossy` / `from_utf16_lossy`, preventing crashes on non-UTF-8 characters produced by Windows `dir` or PowerShell redirection.
- **Non-Destructive GUID Normalization**:
  Kindle sidecar folders often include an embedded `_[GUID]` token (e.g., `Title_1dfee1b0-1951-49a3-ac24-96823a7a38d9`). `get_delete_folders` strips `_<GUID>` occurrences only when constructing the comparison key against book titles, preserving the full original folder name (including its GUID) in the printed `.sdr` output.
- **Exact .NET Behavioral Parity**:
  - Case-sensitive stripping of leading `<Drive>:\Documents\` (matching `^[A-Za-z]:\\Documents\\`).
  - Case-insensitive exclusion of lines containing `Downloads`, `.cache`, or `dictionary`, and exclusion of `My Clippings.sdr`.
  - Case-insensitive extraction and all-occurrence removal of `.mobi`, `.azw3`, and `.sdr` extensions.
  - Case-insensitive sorting with exact-case tie-breaking, case-insensitive substring matching for orphan detection, and stdout missing-file reporting with exit code `0`.
- **Self-Contained Release Executable**:
  `[profile.release]` uses `lto = true` and `strip = true`, yielding a standalone `kindle.exe` with no .NET runtime or external DLL dependencies.
