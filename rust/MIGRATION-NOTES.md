# Foliate pure-kernel Rust port notes

Scope: ten isolated pure-function seams extracted into `src/pure-*.js` modules and ported
into `rust/pure-*/` verification crates (Wave 1: seven units; Wave 2: `speech`,
`generate-gresource` and `image-viewer`). The original GJS/GTK/Adwaita/GObject/WebKit,
DOM/Intl, Gio and Node fs/path shells remain in JavaScript. No original unit has been
switched over to Rust.

## Verification status

- Characterization suite: `node --test tests/characterization.test.mjs` -> 11/11 passing.
- JS syntax: `node --check` passes for all new seam modules and modified host modules.
- Rust gates: all ten crates pass `rust-anything gate` with every recorded case matching
  and held-out fresh/perturbed checks matching the originals.
  - Wave 1 (unchanged): `rust/pure-language-map`: 114/114 (6 lines covered)
  - Wave 1: `rust/pure-themes`: 136/136; `rust/pure-toc`: 120/120;
    `rust/pure-search`: 22/22; `rust/pure-format`: 269/269;
    `rust/pure-reader-markup`: 263/263; `rust/pure-utils`: 141/141
  - Wave 2: `rust/pure-speech`: 364/364 cases (28/28 source lines covered)
  - Wave 2: `rust/pure-gresource`: 357/357 cases (33/33 source lines covered)
  - Wave 2: `rust/pure-image-viewer`: 273/273 cases (25/25 source lines covered)
  - Total: 2,059 recorded characterization cases plus held-out inputs.
- Wave 1 replay compares error classes for its 36 throwing cases (9 in `pure-toc`, 16 in
  `pure-search`, 8 in `pure-themes`, 3 in `pure-format`); exact message text was not locked
  with `record --messages`. Wave 2 recordings were made with `--messages` (stored in
  `recorded-from.json`), but their fixtures contain no throwing cases, so no Wave 2 error
  text is exercised yet.
- No `unsafe` in any `src/port.rs` (`#![forbid(unsafe_code)]`); generated N-API wrapper
  code contains 5 `unsafe` blocks, each documented with `// SAFETY:`.
- No `known-diffs.jsonl` entries and no `[[size]]` decisions were added.

## Per-file migration record

### Pure seams (logic moved to Rust, JS seam kept as source/verification counterpart)

| File | Moved to Rust | Stayed in JS | Unsafe | Bridge gap |
| --- | --- | --- | --- | --- |
| `src/pure-language-map.js` | `formatLanguageMap`: truthiness, string passthrough, JS `Object.keys` index ordering and first-value lookup. | Pure ES module wrapper imported by `book-info.js`. | None in `rust/pure-language-map/src/port.rs`. | Node/N-API verification adapter only; no GJS loader. |
| `src/pure-themes.js` | `themeFromJSON`: `.json` suffix fallback, nullish label behavior, light/dark field selection, property-access errors. | Pure ES module wrapper imported by `themes.js`. | None in `rust/pure-themes/src/port.rs`. | Verification-only N-API adapter; exact throw text not message-locked. |
| `src/pure-toc.js` | `tocParentIds`: map insertion/duplicate-id last-wins, object/primitive key semantics, string iteration, parent chain and errors. | Pure ES module wrapper imported by `toc.js`. | None in `rust/pure-toc/src/port.rs`. | Verification-only N-API adapter; `toc.js` shell recomputes from `#toc` per `getParents` call (see gaps). |
| `src/pure-search.js` | `formatExcerpt`: the five GMarkup escapes and `<b>` wrapping. | Pure ES module wrapper imported by `search.js`. | None in `rust/pure-search/src/port.rs`. | Verification-only N-API adapter; `g_markup_escape_text` host call path stays in JS. |
| `src/pure-format.js` | `normalizeDateInput`: BCE/year padding/splitting and errors; `getRegionEmoji`: UTF-16 length and regional-indicator codepoint mapping. | Pure ES module wrapper imported by `format.js`. | None in `rust/pure-format/src/port.rs`. | Verification-only N-API adapter; `Intl`/`Date`/locale logic stays in JS. |
| `src/pure-reader-markup.js` | `prepareHTML` and `finalizePangoMarkup`: JS whitespace set (including BOM, excluding U+0085), newline conversion/collapse, blank-line collapse and GMarkup entity protection. | Pure ES module wrapper imported by `reader/markup.js`. | None in `rust/pure-reader-markup/src/port.rs`. | Verification-only N-API adapter; DOMParser traversal and `unescapeHTML` stay in JS. |
| `src/pure-utils.js` | `camel`: JS lowercasing, `[-:](.)` regex semantics and per-unit uppercase expansion. | Pure ES module wrapper imported by `utils.js`. | None in `rust/pure-utils/src/port.rs`. | Verification-only N-API adapter. |
| `src/pure-speech.js` | `parseSSIPLine`: UTF-16 slice framing; `formatSpeakPayload`: first literal `\r\n.` escape + terminator; `parseVoiceRow`: tab split with undefined fields. | Pure ES module wrapper imported by `speech.js`. | None in `rust/pure-speech/src/port.rs`. | Verification-only N-API adapter; Gio socket, spawn, async line reading and event/response state stay in JS. |
| `src/pure-gresource.js` | `matchesFilter`: exclude-then-suffix scan; `formatFile`: compressed XML element; `renderGResource`: indented manifest template. | Pure ES module wrapper imported by `generate-gresource.js`. | None in `rust/pure-gresource/src/port.rs`. | Verification-only N-API adapter; `readdir`, path joins and file writing stay in Node. |
| `src/pure-image-viewer.js` | `applyZoom`: nullish reset and additive scale; `applyRotation`: JS `% 360`; `actionAvailability`: three scale thresholds. | Pure ES module wrapper imported by `image-viewer.js`. | None in `rust/pure-image-viewer/src/port.rs`. | Verification-only N-API adapter; GTK/GdkPixbuf scaling, rotation, actions and shortcuts stay in JS. |

### Original host modules (shells retained in JS/GJS)

| File | Delegates to pure seam | Stayed in JS/GJS | Unsafe / bridge gap |
| --- | --- | --- | --- |
| `src/book-info.js` | Re-exports and uses `formatLanguageMap`. | GTK/Adw/Pango widgets, `gettext`, metadata layout, `format` calls. | No Rust call wired into GJS. |
| `src/toc.js` | `getParents` calls `tocParentIds`. | GObject/GTK ListView, tree model, signals, selection and scroll behavior. | No GJS loader; rebuild-per-call mutation edge below. |
| `src/search.js` | Search results call `formatExcerpt`. | GTK/GObject/Pango UI, async generator, settings, list model. | No GJS loader. |
| `src/themes.js` | Custom theme JSON loading calls `themeFromJSON`. | GTK CSSProvider, `GLib`, `gettext`, built-in themes and CSS injection. | No GJS loader. |
| `src/format.js` | `date` calls `normalizeDateInput`; language formatting calls `getRegionEmoji`. | `Intl`, `Gio.Settings`, `GLib`, `gettext`, locale matching and formatting. | No GJS loader. |
| `src/utils.js` | `makeDataClass.toCamel` uses `camel`. | GTK/Adw/GObject/Gio/GLib/Gdk/GdkPixbuf helper shell. | No GJS loader. |
| `src/reader/markup.js` | `toPangoMarkup` calls `prepareHTML` and `finalizePangoMarkup`. | DOM traversal, DOMParser, `unescapeHTML`, entity re-escaping. | No GJS loader; `src/foliate-js/` is empty so reader files are not runnable. |
| `src/speech.js` | `#receive` uses `parseSSIPLine`; `speak` uses `formatSpeakPayload`; `listSynthesisVoices` uses `parseVoiceRow`. | Gio/GLib subprocess and socket I/O, promises, response/event callbacks, SSIP command methods. | No GJS loader; Wave 2 units are verification-only. |
| `src/generate-gresource.js` | `getFiles` uses `formatFile`; local `filter` delegates to `matchesFilter`; result uses `renderGResource`. | Top-level await, `readdir`/`writeFile`, `path.join`, `getIcons` and directory list. | No GJS/Node Rust binding; script still runs entirely in Node ESM. |
| `src/image-viewer.js` | `zoom` uses `applyZoom`; `rotate` uses `applyRotation`; `#updateActions` sets action state from `actionAvailability`. | GObject/GTK template, GdkPixbuf resize/rotate, actions, shortcuts, drag gesture. | No GJS loader; GdkPixbuf code remains JS. |
| `src/gresource.xml` | Added all ten `pure-*.js` files to installed resources (seven in Wave 1, three in Wave 2). | Existing app/resource list unchanged, including missing `foliate-js/` references. | GResource rebuild unavailable (no Meson/Ninja/glib-compile-resources path verified). |

### Verification artifacts

| Path | Purpose | Notes |
| --- | --- | --- |
| `tests/characterization.test.mjs` | Direct JS characterization of the seven pure seams. | 8/8 tests pass; no Rust host integration claimed. |
| `tests/characterization/*.inputs.jsonl` | Pinned fixture inputs for all ten crates (`speech`, `gresource`, `image-viewer` added in Wave 2). | Covers Unicode/CJK, malformed values, numeric edge markers and Unicode case rules. |
| `rust/pure-*/` | `napi-rs` verification crates generated by `rust-anything bridge`; `src/port.rs` implemented. | Verification-only adapters; no production GJS loader exists. |
| `rust/audit.jsonl` | Tool-generated `rust-anything` audit log. | Not hand-edited. |

## Unresolved gaps and honest readiness

1. **No production GJS integration:** The Rust code is reachable only through Node/N-API
   verification crates. `enable`/production loading in GJS was not performed and no host
   wiring exists.
2. **Host build/runtime unverified:** `gjs`, GTK4, libadwaita, WebKitGTK, Meson, Ninja and
   the wasm target/tooling are unavailable in this environment, so the Foliate application
   was not built or smoke-tested.
3. **Missing `src/foliate-js/`:** The directory is empty, blocking reader/OPDS/annotation
   behavior that the retained JS shells and `src/gresource.xml` reference.
4. **`toc.js` mutation edge:** Original load-time maps may have observed later mutations
   differently from the current `getParents` implementation, which re-derives maps from
   `this.#toc` on each call. Static recorded/held-out cases pass, but mutation after
   `load()` was not characterized or preserved.
5. **Error text and dynamic host APIs:** Wave 1 replay gates verify error classes rather than
   message text; Wave 2 recordings request message comparisons but currently have no throwing
   fixtures. Dynamic/JS-standard-library behavior such as `Intl`, `Date`, DOM parsing,
   Gio async I/O and GMarkup/DOM escaping shells remain in JS.
6. **Wave 2 seam boundaries:** Speech, GResource and image-viewer ports cover only the pure
   formatting/decision helpers listed above; host I/O, GTK/GdkPixbuf calls and executable
   wiring remain JS. Calls outside declared parameter types were not recorded; e.g.
   `renderGResource` with a non-array argument is outside the `string[]` seam contract.

Overall readiness: **pure kernels implemented and gate-verified under Node; Foliate itself
is not migrated or production-ready.** Remaining JS units and host integration are
unported.
