# csv-to-html-report — High-Performance CSV to Print-Ready HTML Report Generator

A blazing-fast Rust CLI tool that converts large CSV files (TDS/financial data) into professionally styled, print-ready HTML tables. Designed for tax compliance systems where processing 38,000+ records with minimal memory footprint is critical. Also supports **WebAssembly (WASM)** compilation for browser or edge-runtime deployment.

---

## Features

- Converts large CSV files into styled, print-ready HTML tables
- Auto-detects numeric columns and right-aligns them
- Generates report with timestamp (date of generation)
- Handles 38,000+ rows with buffered streaming I/O (low memory usage)
- Validates column count to prevent row misalignment
- Print-aware CSS (`page-break-inside`, `page-break-after`, `thead` repeat)
- Supports custom separator characters
- Compiles to **WebAssembly (wasm32-wasip1)** for edge/browser deployment
- Generic over `BufRead` + `Write` — easily testable and adaptable

---

## Tech Stack

| Technology                     | Purpose                                |
| ------------------------------ | -------------------------------------- |
| Rust 2024                      | Core language                          |
| chrono 0.4                     | Date/time formatting for report header |
| wasm32-wasip1                  | WebAssembly compilation target         |
| std::io::BufReader / BufWriter | Buffered streaming I/O                 |

---

## Requirements

- **Rust** (edition 2024) — install via [rustup.rs](https://rustup.rs)
- For WASM build: `wasm32-wasip1` target

### Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Add WASM target (optional)

```bash
rustup target add wasm32-wasip1
```

---

## Build

### Native (Windows / Linux / macOS)

```bash
cargo build --release
```

Output binary: `target/release/htmlTemplating-rust.exe` (Windows) or `target/release/htmlTemplating-rust` (Linux/macOS)

### WebAssembly (WASM)

```bash
cargo build --release --target wasm32-wasip1
```

Output: `target/wasm32-wasip1/release/htmlTemplating-rust.wasm`

---

## Usage

```bash
cargo run -- "<path_to_csv>" "<path_to_output_html>"
```

### Example

```bash
cargo run -- "D:\Taxcpc-Backend-New\htmltemplating-rust\data.csv" "D:\Taxcpc-Backend-New\htmltemplating-rust\output.html"
```

Or using the compiled binary directly:

```bash
./htmlTemplating-rust data.csv output.html
```

### Arguments

| Position | Argument             | Description                        |
| -------- | -------------------- | ---------------------------------- |
| 1        | `<csv_file_path>`    | Path to the input CSV file         |
| 2        | `<output_html_path>` | Path for the generated HTML output |

---

## CSV Format

The tool expects a standard comma-separated CSV file with a header row on line 1.

**Example:**

```
Branch Code,CUSTOMER ID,PAN Number,Name-Deductee,Tran. Amount,TDS Amount,Deduct Reason,Panno Verified
GKKBO001,0000091422,AEBPC4408D,CANDY P T,16067,0,B,Y
GKKBO001,0000118853,AMEPV8754E,VANAJA RADHAKRISHNAN,969,0,B,Y
```

- Header row → rendered as `<thead>` with grey background
- Data rows → rendered as `<tbody>`
- Numeric cells → automatically right-aligned

---

## Output HTML

The generated HTML is print-ready and includes:

- Report title (`Large CSV Report` by default — configurable in `main.rs`)
- Generation date in `DD-Mon-YYYY` format
- Styled table with border-collapse, header highlighting
- CSS rules: `page-break-inside: avoid`, `thead { display: table-row-group }` for clean multi-page printing

---

## Project Structure

```
.
├── Cargo.toml          # Project manifest and dependencies
├── src/
│   └── main.rs         # Core logic: CSV parser + HTML generator + CLI entry
├── data.csv            # Sample TDS financial data (38,340 rows)
└── cmd.txt             # Quick reference build/run commands
```

---

## Performance

| Metric                | Value                                                   |
| --------------------- | ------------------------------------------------------- |
| Input rows handled    | 38,340+ rows                                            |
| I/O strategy          | Buffered streaming (BufReader/BufWriter)                |
| Memory model          | Line-by-line processing, no full CSV loaded into memory |
| Binary size (release) | Minimal — single static binary                          |

---

## License

MIT
