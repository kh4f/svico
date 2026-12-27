# 🖼️ Svico

[![crates.io](https://img.shields.io/crates/v/svico.svg?style=flat-square&label=crates.io&logo=rust&labelColor=F54900&color=FFE2DB)](https://crates.io/crates/svico)&nbsp;
[![downloads](https://img.shields.io/crates/d/svico.svg?style=flat-square&label=%F0%9F%93%A5%20downloads&labelColor=F54900&color=FFE2DB)](https://crates.io/crates/svico)&nbsp;
[![docs](https://img.shields.io/docsrs/svico?style=flat-square&label=%F0%9F%93%8B%20docs&labelColor=F54900&color=FFE2DB)](https://docs.rs/svico)

**Svico** /ˈsvaɪkoʊ/ is an **SVG-to-ICO converter** optimized for the **smallest lossless output**.

It renders an SVG into PNG layers at each requested size, losslessly compresses them with [Oxipng](https://crates.io/crates/oxipng), and assembles them into a single `.ico` file.

## 🕹️ CLI

```bash
cargo install svico
```

<sup>or download a [prebuilt binary](https://github.com/kh4f/svico/releases)</sup>

```bash
Usage: svico <input.svg> [options]

Options:
  -o, --output <path>  Output .ico path or directory [<input>.ico]
  -s, --sizes <sizes>  Comma-separated icon sizes in 1..=256 [16,24,32,256]
  -h, --help           Print help

Examples:
  svico icon.svg                          # -> icon.ico (16,24,32,256)
  svico icon.svg -o app/favicon.ico       # -> app/favicon.ico (16,24,32,256)
  svico icon.svg -o icons/ -s 64,128,256  # -> icons/icon.ico (64,128,256)
```

## 🧩 API

```toml
[dependencies]
svico = "0.4"
```

```rust
fn main() -> anyhow::Result<()> {
    svico::convert("icon.svg", "icon.ico", &[16, 24, 32, 256])?;
    Ok(())
}
```