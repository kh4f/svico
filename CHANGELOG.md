# Changelog

## v1.0.0

### ✨ Features
- **Per-layer and total timings**: conversion now reports how long each PNG layer takes to render and compress, plus the total duration in milliseconds. [🡥](https://github.com/kh4f/svico/commit/19df719)

### 🩹 Fixes
- **Validated sizes in the library API**: `convert()` now rejects an empty size list or sizes outside `1..=256`, preventing invalid ICO output for library callers. [🡥](https://github.com/kh4f/svico/commit/f77ea1b)

### 🎨 Style
- **Simpler, aligned conversion log**: sizes are always shown in bytes, layer rows are right-aligned, the header shows `input -> output`, and the final summary is the `= ico` row. [🡥](https://github.com/kh4f/svico/commit/a9c7a68) [🡥](https://github.com/kh4f/svico/commit/0b99ad8)

### 📋 Docs
- **Documented `convert()` parameters**: rustdoc now covers `svg_path`, `ico_path`, `sizes`, and error conditions. [🡥](https://github.com/kh4f/svico/commit/dfe483b)

**<sub>2026-12-27&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.4.0...v1.0.0)</sub>**

## v0.4.0

### ✨ Features
- **Output directories**: `-o`/`--output` can now target an existing directory or a path ending in `/` or `\\`; Svico writes the `<input_name>.ico` file inside it. [🡥](https://github.com/kh4f/svico/commit/0cd8c29)
- **Help without arguments**: running `svico` without an input now prints the full help text before reporting the missing SVG path. [🡥](https://github.com/kh4f/svico/commit/ef1f530)

### 📋 Docs
- **Clearer CLI examples**: the help and README now clarify the size argument and show expected output paths, including directory output. [🡥](https://github.com/kh4f/svico/commit/4bf176f)
- **Refreshed project description**: updated the README badges and overview text. [🡥](https://github.com/kh4f/svico/commit/676fc5b)

**<sub>2026-10-03&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.3.6...v0.4.0)</sub>**

## v0.3.6

### 📦 Distribution
- **Cleaner crate keywords**: removed the redundant `rust` keyword from package metadata. [🡥](https://github.com/kh4f/svico/commit/a165fb7)

**<sub>2026-08-24&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.3.5...v0.3.6)</sub>**

## v0.3.5

### 📦 Distribution
- **Richer crates.io links**: added `homepage` and `documentation` metadata, so the crate card in crates.io search results now shows `Homepage` and `Documentation` links. [🡥](https://github.com/kh4f/svico/commit/68f45d0)

**<sub>2026-08-23&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.3.4...v0.3.5)</sub>**

## v0.3.4

### 🩹 Fixes
- **Auto-created output directories**: conversion now creates missing parent folders of the output path instead of failing. [🡥](https://github.com/kh4f/svico/commit/964fdd0)

**<sub>2026-08-23&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.3.3...v0.3.4)</sub>**

## v0.3.3

### ⚡ Performance
- **Smaller binary**: trimmed unused `oxipng` features (`binary`, `parallel`, `zopfli`) and their dependencies, shrinking the release binary by ~4% with identical output. [🡥](https://github.com/kh4f/svico/commit/fd0d5ff)

### 📋 Docs
- **Pronunciation guide**: the README now shows how to pronounce Svico (`/ˈsviːkoʊ/`). [🡥](https://github.com/kh4f/svico/commit/9a55656)

### 📦 Distribution
- **Direct binary in zips**: prebuilt release zips now place the executable at the archive root, so extracting yields `svico` immediately. [🡥](https://github.com/kh4f/svico/commit/0647223)

**<sub>2026-08-08&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.3.2...v0.3.3)</sub>**

## v0.3.2

### 📋 Docs
- **Updated README badges**: status badges now use emoji labels and a Rust logo on the crates.io version badge. [🡥](https://github.com/kh4f/svico/commit/5bdcb65)
- **Consistent branding**: the README now writes `Svico` and links `Oxipng` with its official crates.io name. [🡥](https://github.com/kh4f/svico/commit/04f5a80)

**<sub>2026-08-07&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.3.1...v0.3.2)</sub>**

## v0.3.1

### 📋 Docs
- **Up-to-date dependency example**: the API section now points to `svico = "0.3"`, matching the latest release. [🡥](https://github.com/kh4f/svico/commit/5f86e5b)

**<sub>2026-08-07&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.3.0...v0.3.1)</sub>**

## v0.3.0

### ✨ Features
- **Clearer conversion logs**: `svico` now shows a `Generating ... from ...` header with the target sizes, right-aligned per-layer sizes, and a `Done!` summary with human-readable `B`/`KiB` counts. [🡥](https://github.com/kh4f/svico/commit/e7baca2)

### 📋 Docs
- **Status badges**: the README now shows crates.io version, download counts, and docs.rs badges up top. [🡥](https://github.com/kh4f/svico/commit/a27b5ee)
- **Concise intro**: the tagline is followed by a one-line explanation of how `svico` renders, compresses, and assembles the ICO. [🡥](https://github.com/kh4f/svico/commit/35f6453)

**<sub>2026-08-07&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.2.0...v0.3.0)</sub>**

## v0.2.0

### 🚨 BREAKING CHANGES
- **Reduced public API**: the library now exposes only the `convert` function; `DEFAULT_SIZES`, `AnyResult`, `render_to_png`, and `build_ico` are no longer exported. [🡥](https://github.com/kh4f/svico/commit/6d98920)

### ✨ Features
- **CLI help output**: added `-h`/`--help` support that prints usage, options, and examples. [🡥](https://github.com/kh4f/svico/commit/a599aa4)
- **Helpful missing-input message**: running without an input SVG now points to `--help`. [🡥](https://github.com/kh4f/svico/commit/1e1962c)

### 📋 Docs
- **Project README**: documented CLI usage, options, and examples. [🡥](https://github.com/kh4f/svico/commit/d8c69a4)
- **Library API guide**: README now shows using `svico` as a dependency with a `convert` example. [🡥](https://github.com/kh4f/svico/commit/a9f85cb)
- **Prebuilt binary link**: README points to GitHub Releases for ready-made binaries. [🡥](https://github.com/kh4f/svico/commit/368a65f)

**<sub>2026-08-07&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/compare/v0.1.0...v0.2.0)</sub>**

## v0.1.0

### ✨ Features
- **SVG to ICO conversion**: added an initial `.svg` → `.ico` pipeline that renders at 16/24/32/256 px, encodes the layers as PNG, and assembles them into a single ICO file. [🡥](https://github.com/kh4f/svico/commit/b36cb72)
- **Custom output path**: added a positional SVG input and an optional `-o`/`--output` flag with unknown-option detection. [🡥](https://github.com/kh4f/svico/commit/8fca49e)
- **Custom layer sizes**: added the `-s`/`--sizes` option to choose layer sizes (defaults to `16,24,32,256`, validated to the 1–256 range). [🡥](https://github.com/kh4f/svico/commit/75fa69d)

### ⚡ Performance
- **Smaller ICO files**: PNG layers are now compressed with oxipng at max compression to shrink the resulting `.ico` size. [🡥](https://github.com/kh4f/svico/commit/9104b4d)

### 📋 Docs
- **Documented ICO pipeline**: added documentation for the ICO format and the rendering pipeline. [🡥](https://github.com/kh4f/svico/commit/9532ec7)

**<sub>2026-08-06&ensp;•&ensp;[Diff](https://github.com/kh4f/svico/commits/v0.1.0)</sub>**