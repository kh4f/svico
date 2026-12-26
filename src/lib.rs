use std::{fs, path::Path, time::Instant};

use resvg::{tiny_skia, usvg};

/// Renders an SVG file to an ICO file containing PNG layers of the given sizes.
///
/// # Arguments
///
/// - `svg_path` - path to the source SVG file
/// - `ico_path` - path of the output ICO file (missing parent directories are created;
///   an existing file is overwritten)
/// - `sizes` - square layer dimensions in pixels (must be non-empty, with every
///   value in `1..=256`)
pub fn convert(
    svg_path: impl AsRef<Path>,
    ico_path: impl AsRef<Path>,
    sizes: &[u32],
) -> anyhow::Result<()> {
    anyhow::ensure!(!sizes.is_empty(), "at least one size must be provided");
    if let Some(&size) = sizes.iter().find(|&&size| !(1..=256).contains(&size)) {
        anyhow::bail!("size {size} is out of range 1..=256");
    }

    let started = Instant::now();
    let svg_path = svg_path.as_ref();
    let ico_path = ico_path.as_ref();

    let sizes_list = sizes
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    println!(
        "Generating '{}' from '{}' with sizes: {sizes_list}",
        ico_path.display(),
        svg_path.display()
    );

    let svg_data = fs::read(svg_path)?;
    let svg_tree = usvg::Tree::from_data(&svg_data, &usvg::Options::default())?;
    let svg_size = svg_tree.size();

    let png_layers = sizes
        .iter()
        .map(|&size| {
            let layer_started = Instant::now();
            let png = render_to_png(&svg_tree, &svg_size, size)?;
            let elapsed = layer_started.elapsed().as_millis();
            let label = format!("{size}×{size}");
            println!("  - {label:<7}   {:>4} B   {:>4} ms", png.len(), elapsed);
            Ok::<_, anyhow::Error>((size, png))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;

    let ico = build_ico(&png_layers);

    if let Some(parent) = ico_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }

    fs::write(ico_path, &ico)?;
    println!(
        "Done! '{}' is {} B in {} ms",
        ico_path.display(),
        ico.len(),
        started.elapsed().as_millis()
    );
    Ok(())
}

/// Renders the SVG to a `size`×`size` PNG layer.
fn render_to_png(
    svg_tree: &usvg::Tree,
    svg_size: &usvg::Size,
    size: u32,
) -> anyhow::Result<Vec<u8>> {
    let mut pixmap = tiny_skia::Pixmap::new(size, size)
        .ok_or_else(|| anyhow::anyhow!("failed to allocate pixmap"))?;

    let scale = (size as f32 / svg_size.width()).min(size as f32 / svg_size.height());
    let dx = (size as f32 - svg_size.width() * scale) / 2.0;
    let dy = (size as f32 - svg_size.height() * scale) / 2.0;

    resvg::render(
        svg_tree,
        tiny_skia::Transform::from_scale(scale, scale).post_translate(dx, dy),
        &mut pixmap.as_mut(),
    );

    encode_png(size, size, &unpremultiply(pixmap.data()))
}

/// Builds an ICO container from PNG layers.
///
/// See [the ICO file format spec](https://en.wikipedia.org/wiki/ICO_(file_format)#File_structure).
fn build_ico(png_layers: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let layer_count = png_layers.len() as u16;
    let mut ico = Vec::new();

    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type: icon
    ico.extend_from_slice(&layer_count.to_le_bytes()); // image count

    // ICONDIRENTRY array
    let mut offset = 6u32 + 16 * layer_count as u32;
    for &(dim, ref buf) in png_layers {
        let wh = if dim == 256 { 0 } else { dim as u8 }; // 0 == 256
        ico.extend_from_slice(&[wh, wh, 0, 0]); // w, h, colors, reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
        ico.extend_from_slice(&(buf.len() as u32).to_le_bytes()); // size
        ico.extend_from_slice(&offset.to_le_bytes()); // offset
        offset += buf.len() as u32;
    }

    // PNG blobs
    for (_, buf) in png_layers {
        ico.extend_from_slice(buf);
    }

    ico
}

/// Encodes RGBA to PNG, then losslessly re-compresses with oxipng.
fn encode_png(width: u32, height: u32, rgba: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut data = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut data, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        encoder.set_filter(png::Filter::NoFilter);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(rgba)?;
    }

    Ok(oxipng::optimize_from_memory(
        &data,
        &oxipng::Options::max_compression(),
    )?)
}

/// Converts premultiplied alpha back to straight RGBA.
fn unpremultiply(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();

    for px in out.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let alpha = a as f32 / 255.0;
            for c in &mut px[..3] {
                *c = (*c as f32 / alpha).clamp(0.0, 255.0).round() as u8;
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn rejects_empty_sizes() {
        let err = convert("in.svg", "out.ico", &[]).unwrap_err();

        assert_eq!(err.to_string(), "at least one size must be provided");
    }

    #[test]
    fn rejects_out_of_range_sizes() {
        for sizes in [&[0][..], &[257][..]] {
            let err = convert("in.svg", "out.ico", sizes).unwrap_err();

            assert_eq!(
                err.to_string(),
                format!("size {} is out of range 1..=256", sizes[0])
            );
        }
    }
}
