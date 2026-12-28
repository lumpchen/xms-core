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

Rendering/editing is built on storytold's Rust libraries pinned by commit. The local patched copies live in [`craft/`](craft) (only the crates actually referenced are committed, see `.gitignore`):

- `src/search.rs`: `Library::search_in_source(q, source_id)` optionally limits results to one source folder; `Library::count_documents_in_source(source_id)` counts its documents; `Library::get_document_by_path(path)` looks up a document by its stored path.
- `craft/deckcraft-xms` — DeckCraft with the xms render-port changes; referenced as path dependencies (`craft/deckcraft-xms/crates/*`) directly from this crate's `Cargo.toml`.
- `craft/craft-libs-xms` — the patched craft-libs crates that `deckcraft-xms` depends on by relative path.

The remaining entries in `[patch.crates-io]` (hayro / vello / kurbo / krilla / linesweeper → craft-libs git rev) patch crates.io dependencies of `craft-pdf` / `wordcraft-pdf` / `deckcraft-pdf`. Cargo only honours `[patch]` from a workspace root, so consumers (`xms-app`, `xms-server`) keep the same small `[patch.crates-io]` block in their root `Cargo.toml` (no local `craft/` copy is needed there). Keep these pins in sync with this file when bumping them.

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
