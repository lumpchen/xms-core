# xms-core

Shared core library of the xms family:

- **[xms-app](../xms-app)** — offline desktop document assistant (Tauri + React)
- **[xms-server](../xms-server)** — browser/server edition (axum + React)

`xms-core` is UI-agnostic: collecting folders, extracting metadata/text (with OCR), SQLite FTS5 full-text search, tags, in-process preview/rendering (PDF, Word, PowerPoint, Excel, images), document editing sessions (PDF/Word/PPT), slideshow state, invisible watermarks and leak tracing, Q&A retrieval, embeddings and local GGUF model bindings.

## Usage

Both applications depend on this repository as a pinned git dependency:

```toml
xms-core = { git = "https://github.com/lumpchen/xms-core", rev = "<commit>" }
```

Enable the features you need:

| feature | purpose |
|---|---|
| `pdf-preview` | PDF page rendering (hayro via craft-libs) |
| `pdf-edit` | PDF editing (includes `pdf-preview`) |
| `word-preview` | Word rendering and editing |
| `pptx-preview` | PowerPoint rendering, editing and slideshow |
| `excel-preview` | Excel grid and PDF export |
| `image-preview` | Image decoding and resizing |
| `paddle-ocr` | PaddleOCR via ONNX Runtime |
| `llm` | Local llama.cpp Q&A and embeddings |

### Patches and `craft/`

Rendering/editing is built on storytold's Rust libraries pinned by commit. The local patched copies live in [`craft/`](craft) (only the crates actually referenced are committed, see `.gitignore`).

Cargo ignores `[patch]` sections in dependency manifests, so every consumer workspace (xms-app, xms-server) keeps its own copy of `craft/` and the same `[patch.crates-io]` / `[patch."https://github.com/storytold/deckcraft"]` blocks in its root `Cargo.toml`. They are also present here so this repository can be built and tested on its own.

## Build and test

Requirements: Rust 1.95+, CMake, C/C++ toolchain; network access on first build for the pinned git dependencies.

```sh
cargo check --no-default-features        # core indexing/search only
cargo check                              # all pure-Rust preview/edit features
cargo test                               # unit + integration tests (tests/ fixtures included)
```

OCR models (`PaddleOCR`) are not shipped in this repository; set `XMS_PADDLE_DIR` to a directory with `det.onnx`, `cls.onnx`, `rec.onnx` and `keys.txt` (or `XMS_TESSERACT` for the Tesseract fallback) to run OCR tests.

## Bundled assets

- `assets/fonts/LXGWWenKaiLite-Regular.ttf` — CJK fallback font embedded into `pdf_edit` (SIL OFL, see `OFL-LXGWWenKaiLite.txt`).

## License

MIT
