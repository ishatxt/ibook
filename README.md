# iBook

A hybrid e-book reader: Rust pure kernels + Foliate GTK4/GJS shell.

Based on [Foliate 3.3.0](https://github.com/johnfactotum/foliate).

## Architecture

- **Rust pure kernels** (10 crates under `rust/pure-*`): Verified deterministic logic extracted from the original JavaScript, ported to Rust with 100% behavioral parity via `rust-anything` characterization testing.
- **GJS/GTK4 shell**: The original Foliate UI, WebKitGTK rendering, and platform integration remain in JavaScript/GJS.
- **C-ABI bridge** (`rust/ibook-ffi`): A `cdylib` exposing the Rust kernels to GJS via GObject-Introspection, with a deterministic JS fallback when the native library is unavailable.

## Verified Pure Kernels

| Crate | JS Seam | Functions |
|-------|---------|-----------|
| `pure-format` | `src/pure-format.js` | `normalizeDateInput`, `getRegionEmoji` |
| `pure-gresource` | `src/pure-gresource.js` | `matchesFilter`, `formatFile`, `renderGResource` |
| `pure-image-viewer` | `src/pure-image-viewer.js` | `applyZoom`, `applyRotation`, `actionAvailability` |
| `pure-language-map` | `src/pure-language-map.js` | `formatLanguageMap` |
| `pure-reader-markup` | `src/pure-reader-markup.js` | `prepareHTML`, `finalizePangoMarkup` |
| `pure-search` | `src/pure-search.js` | `formatExcerpt` |
| `pure-speech` | `src/pure-speech.js` | `parseSSIPLine`, `formatSpeakPayload`, `parseVoiceRow` |
| `pure-themes` | `src/pure-themes.js` | `themeFromJSON` |
| `pure-toc` | `src/pure-toc.js` | `tocParentIds` |
| `pure-utils` | `src/pure-utils.js` | `camel` |

All 10 crates pass `rust-anything gate` with 2,059 total recorded characterization cases.

## Building

### Dependencies

- `gjs` ≥ 1.82
- `gtk4` ≥ 4.12
- `libadwaita-1` ≥ 1.8
- `webkitgtk-6.0` ≥ 2.40.1
- `meson` ≥ 0.62
- `ninja`
- `cargo` (Rust 1.97+)
- `pkg-config`
- `glib-compile-resources`
- `g-ir-compiler` (optional, for regenerating the FFI typelib)

### Build Commands

```bash
# Configure and build
meson setup build --wipe
ninja -C build

# Run tests (validates desktop, schema, appstream, and the GJS↔Rust bridge)
meson test -C build

# Run the application from the build directory
meson devenv -C build ./src/foliate /path/to/book.epub

# Or install and run from the install prefix
sudo ninja -C build install
foliate /path/to/book.epub

# Install to a local prefix (no sudo)
meson setup build --prefix $PWD/run
ninja -C build install
GSETTINGS_SCHEMA_DIR=$PWD/run/share/glib-2.0/schemas ./run/bin/foliate /path/to/book.epub
```

### Development

The `meson devenv` command sets up the environment so the application can find:
- The compiled GResource bundle (`IBOOK_GRESOURCE`)
- The Rust FFI shared library and its GI typelib (`LD_LIBRARY_PATH`, `GI_TYPELIB_PATH`, `IBOOK_FFI_LIB`)
- The GSettings schemas (`GSETTINGS_SCHEMA_DIR`)

To run the JS characterization tests (pure kernel unit tests without the native library):

```bash
node --test tests/characterization.test.mjs
```

To verify all Rust gates:

```bash
for c in rust/pure-*; do rust-anything gate "$c"; done
```

### Disabling the Native Bridge

Set `IBOOK_DISABLE_NATIVE=1` to force the JS fallback path:

```bash
IBOOK_DISABLE_NATIVE=1 meson devenv -C build ./src/foliate
```

## Project Structure

```
src/
├── pure-*.js          # JS seam modules (with native bridge + JS fallback)
├── pure-bridge.js     # Runtime loader for the ibook-ffi cdylib
├── foliate-js/        # Upstream Foliate JavaScript bundle (WebKitGTK book rendering)
├── reader/            # EPUB/HTML reader implementation
├── webview.js         # WebKit URI scheme handlers
├── main.js            # Application entry point
└── ...                # Other Foliate shell modules

rust/
├── pure-*/            # 10 verified pure kernel crates
│   ├── src/port.rs    # Authored Rust port (forbid(unsafe_code))
│   ├── src/lib.rs     # N-API bindings (generated)
│   └── Cargo.toml
├── ibook-ffi/         # C-ABI bridge crate
│   ├── src/lib.rs     # FFI entry points (unsafe isolated here)
│   ├── src/dispatch.rs# Safe dispatch to pure kernels
│   ├── IBook-1.0.gir  # GObject-Introspection metadata
│   └── Cargo.toml
└── meson.build        # Meson integration for cargo build

tests/
├── characterization/  # JSONL fixtures for characterization testing
├── characterization.test.mjs  # Node.js test runner
└── ibook-ffi.test.mjs # GJS smoke test for the FFI bridge
```

## License

GPL-3.0-or-later (same as Foliate)
