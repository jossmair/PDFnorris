//! Development-only resampling of the supplied application PNG and Windows ICO directory.
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    let original = image::open(assets.join("pdfnorris.png"))?.into_rgba8();
    assert_eq!(original.width(), original.height());
    let render = |size| {
        image::imageops::resize(&original, size, size, image::imageops::FilterType::Lanczos3)
    };
    render(96).save(assets.join("pdfnorris-ui.png"))?;
    render(256).save(assets.join("pdfnorris-window.png"))?;
    let sizes = [16_u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let frames: Vec<_> = sizes
        .iter()
        .map(|&size| -> Result<Vec<u8>, image::ImageError> {
            let frame = render(size);
            if size == 256 {
                let mut png = std::io::Cursor::new(Vec::new());
                frame.write_to(&mut png, image::ImageFormat::Png)?;
                return Ok(png.into_inner());
            }
            // Explorer expects bottom-up BGRA with straight alpha at smaller sizes.
            let mask_stride = size.div_ceil(32) * 4;
            let mut dib = Vec::new();
            dib.extend(40_u32.to_le_bytes());
            dib.extend(size.to_le_bytes());
            dib.extend((size * 2).to_le_bytes());
            dib.extend(1_u16.to_le_bytes());
            dib.extend(32_u16.to_le_bytes());
            for value in [0, size * size * 4, 0, 0, 0, 0] {
                dib.extend(value.to_le_bytes());
            }
            for y in (0..size).rev() {
                for x in 0..size {
                    let [r, g, b, a] = frame.get_pixel(x, y).0;
                    dib.extend([b, g, r, a]);
                }
            }
            for y in (0..size).rev() {
                let mut mask = vec![0; mask_stride as usize];
                for x in 0..size {
                    if frame.get_pixel(x, y)[3] == 0 {
                        mask[(x / 8) as usize] |= 0x80 >> (x % 8);
                    }
                }
                dib.extend(mask);
            }
            Ok(dib)
        })
        .collect::<Result<_, image::ImageError>>()?;
    let mut ico = vec![0, 0, 1, 0];
    ico.extend((sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + sizes.len() as u32 * 16;
    for (&size, png) in sizes.iter().zip(&frames) {
        ico.extend([size as u8, size as u8, 0, 0]);
        ico.extend(1_u16.to_le_bytes());
        ico.extend(32_u16.to_le_bytes());
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for frame in frames {
        ico.extend(frame);
    }
    fs::write(assets.join("pdfnorris.ico"), ico)?;
    Ok(())
}
