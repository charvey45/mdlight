# MdLight

Pure Rust Markdown viewer/editor for Windows 11.

## Features
- Split editor and live preview
- Open, save, save-as
- File picker support
- Dirty-state tracking
- Markdown title detection and document stats
- `--smoke-test` CLI mode

## Run
```bash
cargo run --release
```

Open a file directly:
```bash
cargo run --release -- C:\Users\you\Notes\draft.md
```

## Smoke test
```bash
cargo run --release -- --smoke-test sample.md
```

## Build
```bash
cargo build --release
```

## Performance test

Run the 5-minute resource test against `sample.md`:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\perf-mdlight.ps1
```

The script launches the release build with `sample.md`, samples CPU and memory over 5 minutes by default, and prints the delta plus average CPU cores used.
