//! Makes photos small enough to share.

use std::io::Cursor;

use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use image::{DynamicImage, ImageDecoder, ImageReader, codecs::jpeg::JpegEncoder};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// A photo of at most 1600 px and a preview of at most 320 px. Encoding again
/// also drops hidden data such as where the photo was taken.
pub fn shrink(data: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut decoder = ImageReader::new(Cursor::new(data)).with_guessed_format()?.into_decoder()?;
    let turned = decoder.orientation()?;
    let mut picture = DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(turned);
    let jpeg = |picture: DynamicImage, quality| -> Result<Vec<u8>> {
        let mut out = Vec::new();
        picture.into_rgb8().write_with_encoder(JpegEncoder::new_with_quality(&mut out, quality))?;
        Ok(out)
    };
    let fit = |p: &DynamicImage, max: u32| -> Result<DynamicImage> {
        let scale = f64::from(max) / f64::from(p.width().max(p.height()));
        if scale >= 1.0 {
            return Ok(p.clone());
        }
        let size = |n: u32| ((f64::from(n) * scale).round() as u32).max(1);
        let mut small = DynamicImage::new(size(p.width()), size(p.height()), p.color());
        Resizer::new().resize(p, &mut small, &ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear)))?;
        Ok(small)
    };
    // JPEG has no transparency and eight bits per colour.
    let full = fit(&DynamicImage::ImageRgb8(picture.into_rgb8()), 1600)?;
    let thumb = fit(&full, 320)?;
    Ok((jpeg(full, 82)?, jpeg(thumb, 75)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_shrunk_and_small_ones_kept() {
        let big = DynamicImage::new_rgb8(2000, 1000);
        let mut png = Vec::new();
        big.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let (full, thumb) = shrink(&png).unwrap();
        let size = |b: &[u8]| {
            let i = image::load_from_memory(b).unwrap();
            (i.width(), i.height())
        };
        assert_eq!((size(&full), size(&thumb)), ((1600, 800), (320, 160)));
        assert!(shrink(b"not a picture").is_err());
    }
}
