use std::{fs, io::Cursor, path::PathBuf};

use resvg::{tiny_skia, usvg};
use svico::convert;

#[test]
fn converts_svg_to_ico() -> anyhow::Result<()> {
    let svg_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/icon.svg");
    let output_path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("icon.ico");
    let sizes = [16, 24, 32, 256];

    convert(&svg_path, &output_path, &sizes)?;
    let ico = fs::read(&output_path)?;
    fs::remove_file(&output_path)?;

    assert_eq!(ico.len(), 6485);

    let layers = parse_ico_layers(&ico)?;
    assert_eq!(layers.len(), sizes.len());

    let svg_data = fs::read(&svg_path)?;
    for (expected_size, (size, png)) in sizes.into_iter().zip(layers) {
        assert_eq!(size, expected_size);

        let (width, height, pixels) = decode_png_rgba(png)?;
        assert_eq!((width, height), (size, size));

        let expected_pixels = render_svg_rgba(&svg_data, size)?;
        assert_eq!(
            pixels, expected_pixels,
            "pixels differ for {size}×{size} layer"
        );
    }

    Ok(())
}

fn parse_ico_layers(data: &[u8]) -> anyhow::Result<Vec<(u32, &[u8])>> {
    anyhow::ensure!(data.len() >= 6, "ICO is too short");
    anyhow::ensure!(data[..4] == [0, 0, 1, 0], "invalid ICO header");
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    anyhow::ensure!(data.len() >= 6 + count * 16, "ICO directory is truncated");

    let mut layers = Vec::with_capacity(count);
    for entry in data[6..6 + count * 16].as_chunks::<16>().0 {
        let width = if entry[0] == 0 {
            256
        } else {
            u32::from(entry[0])
        };
        let height = if entry[1] == 0 {
            256
        } else {
            u32::from(entry[1])
        };
        anyhow::ensure!(width == height, "ICO layer is not square");

        let len = u32::from_le_bytes(entry[8..12].try_into()?) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into()?) as usize;
        let png = data
            .get(offset..offset + len)
            .ok_or_else(|| anyhow::anyhow!("ICO layer is out of bounds"))?;
        layers.push((width, png));
    }

    Ok(layers)
}

fn decode_png_rgba(data: &[u8]) -> anyhow::Result<(u32, u32, Vec<u8>)> {
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info()?;
    let mut buf = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or_else(|| anyhow::anyhow!("PNG is too large"))?
    ];
    let info = reader.next_frame(&mut buf)?;
    anyhow::ensure!(
        info.color_type == png::ColorType::Rgba,
        "PNG layer is not RGBA"
    );
    anyhow::ensure!(
        info.bit_depth == png::BitDepth::Eight,
        "PNG layer is not 8-bit"
    );
    buf.truncate(info.buffer_size());

    Ok((info.width, info.height, buf))
}

fn render_svg_rgba(svg_data: &[u8], size: u32) -> anyhow::Result<Vec<u8>> {
    let tree = usvg::Tree::from_data(svg_data, &usvg::Options::default())?;
    let tree_size = tree.size();
    let mut pixmap = tiny_skia::Pixmap::new(size, size)
        .ok_or_else(|| anyhow::anyhow!("failed to allocate pixmap"))?;

    let scale = (size as f32 / tree_size.width()).min(size as f32 / tree_size.height());
    let dx = (size as f32 - tree_size.width() * scale) / 2.0;
    let dy = (size as f32 - tree_size.height() * scale) / 2.0;

    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale).post_translate(dx, dy),
        &mut pixmap.as_mut(),
    );

    let mut pixels = pixmap.data().to_vec();
    for px in pixels.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let alpha = a as f32 / 255.0;
            for c in &mut px[..3] {
                *c = (*c as f32 / alpha).clamp(0.0, 255.0).round() as u8;
            }
        }
    }

    Ok(pixels)
}
