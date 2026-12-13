//! Decoding, analyzing, transforming, and encoding raster images with pure-Rust codecs.
//!
//! Everything here is CPU-bound and blocking, so async callers run it on a blocking thread.

use std::io::Cursor;

use image::codecs::avif::AvifEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageDecoder, ImageFormat, ImageReader, Limits, Rgba, RgbaImage};
use open_dam_sdk::transformation::{Angle, Crop, Effect, Format, Gravity, Operations, Rgb};
use serde_json::{Map, Value, json};

/// Larger sources are rejected rather than decoded, to bound memory per request.
const MAX_SOURCE_DIMENSION: u32 = 20_000;
const MAX_DECODE_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ImagingError {
    #[error("The image couldn't be read: {0}")]
    Decode(String),
    #[error("The image couldn't be written: {0}")]
    Encode(String),
    #[error("The transformation would produce an image larger than {0}px.")]
    TooLarge(u32),
}

/// A format the pipeline writes, after `f_auto` is negotiated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFormat {
    Jpeg,
    Png,
    Webp,
    Avif,
    Gif,
}

impl OutputFormat {
    pub fn from_format(format: Format) -> Option<Self> {
        Some(match format {
            Format::Jpg => OutputFormat::Jpeg,
            Format::Png => OutputFormat::Png,
            Format::Webp => OutputFormat::Webp,
            Format::Avif => OutputFormat::Avif,
            Format::Gif => OutputFormat::Gif,
            Format::Auto => return None,
        })
    }

    pub fn extension(self) -> &'static str {
        match self {
            OutputFormat::Jpeg => "jpg",
            OutputFormat::Png => "png",
            OutputFormat::Webp => "webp",
            OutputFormat::Avif => "avif",
            OutputFormat::Gif => "gif",
        }
    }

    pub fn mime_type(self) -> &'static str {
        match self {
            OutputFormat::Jpeg => "image/jpeg",
            OutputFormat::Png => "image/png",
            OutputFormat::Webp => "image/webp",
            OutputFormat::Avif => "image/avif",
            OutputFormat::Gif => "image/gif",
        }
    }
}

/// How the output format is chosen: fixed by the URL, or negotiated with the browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatChoice {
    Fixed(OutputFormat),
    /// Opaque images become JPEG; transparent ones WebP when the browser accepts it, PNG otherwise.
    /// AVIF is never picked automatically, because encoding it in pure Rust is slow.
    Auto {
        accepts_webp: bool,
    },
}

impl FormatChoice {
    pub fn resolve(self, has_alpha: bool) -> OutputFormat {
        match self {
            FormatChoice::Fixed(format) => format,
            FormatChoice::Auto { accepts_webp } if has_alpha && accepts_webp => OutputFormat::Webp,
            FormatChoice::Auto { .. } if has_alpha => OutputFormat::Png,
            FormatChoice::Auto { .. } => OutputFormat::Jpeg,
        }
    }

    /// A stable name for caching, which differs whenever the resolved format could differ.
    pub fn cache_name(self) -> &'static str {
        match self {
            FormatChoice::Fixed(format) => format.extension(),
            FormatChoice::Auto { accepts_webp: true } => "auto-webp",
            FormatChoice::Auto { accepts_webp: false } => "auto",
        }
    }
}

pub struct Rendition {
    pub bytes: Vec<u8>,
    pub format: OutputFormat,
    pub width: u32,
    pub height: u32,
}

/// What uploads learn about an image: its size, its average color, and its EXIF data.
#[derive(Debug, PartialEq)]
pub struct Analysis {
    pub width: u32,
    pub height: u32,
    pub has_alpha: bool,
    pub dominant_color: String,
    pub exif: Map<String, Value>,
}

/// Decodes an image, turning it upright according to its EXIF orientation.
pub fn decode(source: &[u8]) -> Result<(DynamicImage, Option<Vec<u8>>), ImagingError> {
    let decode_error = |error: image::ImageError| ImagingError::Decode(error.to_string());

    let mut reader = ImageReader::new(Cursor::new(source))
        .with_guessed_format()
        .map_err(|error| ImagingError::Decode(error.to_string()))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_DIMENSION);
    limits.max_image_height = Some(MAX_SOURCE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);

    let mut decoder = reader.into_decoder().map_err(decode_error)?;
    let orientation = decoder.orientation().map_err(decode_error)?;
    let exif = decoder.exif_metadata().ok().flatten();
    let mut image = DynamicImage::from_decoder(decoder).map_err(decode_error)?;
    image.apply_orientation(orientation);

    Ok((image, exif))
}

pub fn analyze(source: &[u8]) -> Result<Analysis, ImagingError> {
    let (image, exif) = decode(source)?;

    Ok(Analysis {
        width: image.width(),
        height: image.height(),
        has_alpha: image.color().has_alpha(),
        dominant_color: average_color(&image),
        exif: exif.map(read_exif).unwrap_or_default(),
    })
}

/// Applies a chain of operations and encodes the result.
pub fn render(
    source: &[u8],
    chain: &[Operations],
    format: FormatChoice,
    quality: u8,
    max_dimension: u32,
) -> Result<Rendition, ImagingError> {
    let (mut image, _) = decode(source)?;

    for operations in chain {
        image = apply(image, operations, max_dimension)?;
    }

    let format = format.resolve(image.color().has_alpha());
    let bytes = encode(&image, format, quality)?;

    Ok(Rendition {
        bytes,
        format,
        width: image.width(),
        height: image.height(),
    })
}

fn apply(image: DynamicImage, operations: &Operations, max_dimension: u32) -> Result<DynamicImage, ImagingError> {
    let (width, height) = target_size(&image, operations);
    if width.max(height).is_some_and(|size| size > max_dimension) {
        return Err(ImagingError::TooLarge(max_dimension));
    }

    let gravity = operations.gravity.unwrap_or_default();
    let mut image = match (width, height) {
        (None, None) => image,
        (width, height) => {
            let crop = operations.crop.unwrap_or(match operations.aspect_ratio {
                Some(_) => Crop::Fill,
                None => Crop::Scale,
            });
            resize(image, crop, width, height, gravity, operations)
        }
    };

    image = match operations.angle {
        Some(Angle::Rotate90) => image.rotate90(),
        Some(Angle::Rotate180) => image.rotate180(),
        Some(Angle::Rotate270) => image.rotate270(),
        Some(Angle::FlipHorizontal) => image.fliph(),
        Some(Angle::FlipVertical) => image.flipv(),
        None => image,
    };

    for effect in &operations.effects {
        image = apply_effect(image, *effect);
    }

    Ok(image)
}

/// The box an operation targets, filling in a missing side from the aspect ratio or the image.
fn target_size(image: &DynamicImage, operations: &Operations) -> (Option<u32>, Option<u32>) {
    let (width, height) = scaled_dimensions(operations);
    let Some(ratio) = operations.aspect_ratio else {
        return (width, height);
    };

    let (ratio_w, ratio_h) = (f64::from(ratio.width), f64::from(ratio.height));
    match (width, height) {
        (Some(width), None) => (Some(width), Some(scale(width, ratio_h / ratio_w))),
        (None, Some(height)) => (Some(scale(height, ratio_w / ratio_h)), Some(height)),
        (None, None) => {
            let (image_w, image_h) = (f64::from(image.width()), f64::from(image.height()));
            if image_w / image_h > ratio_w / ratio_h {
                (Some(scale(image.height(), ratio_w / ratio_h)), Some(image.height()))
            } else {
                (Some(image.width()), Some(scale(image.width(), ratio_h / ratio_w)))
            }
        }
        both => both,
    }
}

/// The width and height after the device pixel ratio.
fn scaled_dimensions(operations: &Operations) -> (Option<u32>, Option<u32>) {
    let dpr = f64::from(operations.dpr.unwrap_or(10)) / 10.0;

    (
        operations.width.map(|width| scale(width, dpr)),
        operations.height.map(|height| scale(height, dpr)),
    )
}

/// Where a box of `inner` size sits inside a box of `outer` size.
fn offset(gravity: Gravity, outer: (u32, u32), inner: (u32, u32)) -> (u32, u32) {
    let free_x = outer.0.saturating_sub(inner.0);
    let free_y = outer.1.saturating_sub(inner.1);

    let x = match gravity {
        Gravity::West | Gravity::NorthWest | Gravity::SouthWest => 0,
        Gravity::East | Gravity::NorthEast | Gravity::SouthEast => free_x,
        _ => free_x / 2,
    };
    let y = match gravity {
        Gravity::North | Gravity::NorthEast | Gravity::NorthWest => 0,
        Gravity::South | Gravity::SouthEast | Gravity::SouthWest => free_y,
        _ => free_y / 2,
    };

    (x, y)
}

fn scale(value: u32, factor: f64) -> u32 {
    ((f64::from(value) * factor).round() as u32).max(1)
}

fn resize(
    image: DynamicImage,
    crop: Crop,
    width: Option<u32>,
    height: Option<u32>,
    gravity: Gravity,
    operations: &Operations,
) -> DynamicImage {
    let (image_w, image_h) = image.dimensions();

    if crop == Crop::Crop {
        let width = width.unwrap_or(image_w).min(image_w);
        let height = height.unwrap_or(image_h).min(image_h);
        let (x, y) = match (operations.x, operations.y) {
            (None, None) => offset(gravity, (image_w, image_h), (width, height)),
            (x, y) => (
                x.unwrap_or(0).min(image_w - width),
                y.unwrap_or(0).min(image_h - height),
            ),
        };
        return image.crop_imm(x, y, width, height);
    }

    let width = width.unwrap_or_else(|| scale(image_w, f64::from(height.unwrap_or(image_h)) / f64::from(image_h)));
    let height = height.unwrap_or_else(|| scale(image_h, f64::from(width) / f64::from(image_w)));
    let filter = FilterType::CatmullRom;

    match crop {
        Crop::Scale => image.resize_exact(width, height, filter),
        Crop::Fit => image.resize(width, height, filter),
        Crop::Limit if image_w <= width && image_h <= height => image,
        Crop::Limit => image.resize(width, height, filter),
        Crop::Fill => {
            let factor = (f64::from(width) / f64::from(image_w)).max(f64::from(height) / f64::from(image_h));
            let covered = image.resize_exact(
                scale(image_w, factor).max(width),
                scale(image_h, factor).max(height),
                filter,
            );
            let (x, y) = offset(gravity, covered.dimensions(), (width, height));
            covered.crop_imm(x, y, width, height)
        }
        Crop::Pad => {
            let fitted = image.resize(width, height, filter);
            let background = match operations.background {
                Some(Rgb([r, g, b])) => Rgba([r, g, b, 255]),
                None if fitted.color().has_alpha() => Rgba([0, 0, 0, 0]),
                None => Rgba([255, 255, 255, 255]),
            };
            let mut canvas = RgbaImage::from_pixel(width, height, background);
            let (x, y) = offset(gravity, (width, height), fitted.dimensions());
            image::imageops::overlay(&mut canvas, &fitted.to_rgba8(), i64::from(x), i64::from(y));
            DynamicImage::ImageRgba8(canvas)
        }
        Crop::Crop => unreachable!("cropping returns before resizing"),
    }
}

fn apply_effect(image: DynamicImage, effect: Effect) -> DynamicImage {
    match effect {
        Effect::Grayscale => image.grayscale(),
        Effect::Negate => {
            let mut image = image;
            image.invert();
            image
        }
        Effect::Blur(strength) => image.fast_blur(f32::from(strength) / 50.0),
        Effect::Sharpen(strength) => image.unsharpen(f32::from(strength) / 100.0, 1),
        Effect::Brightness(level) => image.brighten((f32::from(level) * 2.55).round() as i32),
        Effect::Contrast(level) => image.adjust_contrast(f32::from(level)),
    }
}

pub fn encode(image: &DynamicImage, format: OutputFormat, quality: u8) -> Result<Vec<u8>, ImagingError> {
    let encode_error = |error: image::ImageError| ImagingError::Encode(error.to_string());
    let mut buffer = Cursor::new(Vec::new());

    match format {
        OutputFormat::Jpeg => {
            let flattened = flatten(image);
            flattened
                .write_with_encoder(JpegEncoder::new_with_quality(&mut buffer, quality))
                .map_err(encode_error)?;
        }
        OutputFormat::Avif => {
            image
                .write_with_encoder(AvifEncoder::new_with_speed_quality(&mut buffer, 8, quality))
                .map_err(encode_error)?;
        }
        OutputFormat::Png => image.write_to(&mut buffer, ImageFormat::Png).map_err(encode_error)?,
        OutputFormat::Webp => {
            let image = match image {
                DynamicImage::ImageRgb8(_) | DynamicImage::ImageRgba8(_) => image.clone(),
                _ if image.color().has_alpha() => DynamicImage::ImageRgba8(image.to_rgba8()),
                _ => DynamicImage::ImageRgb8(image.to_rgb8()),
            };
            image.write_to(&mut buffer, ImageFormat::WebP).map_err(encode_error)?;
        }
        OutputFormat::Gif => {
            DynamicImage::ImageRgba8(image.to_rgba8())
                .write_to(&mut buffer, ImageFormat::Gif)
                .map_err(encode_error)?;
        }
    }

    Ok(buffer.into_inner())
}

/// Places a transparent image on white, since JPEG has no alpha channel.
fn flatten(image: &DynamicImage) -> DynamicImage {
    if !image.color().has_alpha() {
        return DynamicImage::ImageRgb8(image.to_rgb8());
    }

    let mut canvas = RgbaImage::from_pixel(image.width(), image.height(), Rgba([255, 255, 255, 255]));
    image::imageops::overlay(&mut canvas, &image.to_rgba8(), 0, 0);
    DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(canvas).to_rgb8())
}

fn average_color(image: &DynamicImage) -> String {
    let sample = image.thumbnail(64, 64).to_rgba8();
    let (mut red, mut green, mut blue, mut weight) = (0u64, 0u64, 0u64, 0u64);

    for pixel in sample.pixels() {
        let [r, g, b, a] = pixel.0;
        let alpha = u64::from(a);
        red += u64::from(r) * alpha;
        green += u64::from(g) * alpha;
        blue += u64::from(b) * alpha;
        weight += alpha;
    }

    if weight == 0 {
        return "#ffffff".to_owned();
    }

    format!("#{:02x}{:02x}{:02x}", red / weight, green / weight, blue / weight)
}

/// The EXIF fields worth showing beside an asset, in readable form.
fn read_exif(raw: Vec<u8>) -> Map<String, Value> {
    use exif::{In, Tag};

    let Ok(exif) = exif::Reader::new().read_raw(raw) else {
        return Map::new();
    };

    let mut fields = Map::new();
    let text = |tag: Tag| {
        exif.get_field(tag, In::PRIMARY)
            .map(|field| {
                field
                    .display_value()
                    .with_unit(&exif)
                    .to_string()
                    .trim_matches('"')
                    .trim()
                    .to_owned()
            })
            .filter(|value| !value.is_empty())
    };

    for (name, tag) in [
        ("camera_make", Tag::Make),
        ("camera_model", Tag::Model),
        ("lens", Tag::LensModel),
        ("taken_at", Tag::DateTimeOriginal),
        ("exposure", Tag::ExposureTime),
        ("aperture", Tag::FNumber),
        ("iso", Tag::PhotographicSensitivity),
        ("focal_length", Tag::FocalLength),
        ("software", Tag::Software),
        ("artist", Tag::Artist),
        ("copyright", Tag::Copyright),
    ] {
        if let Some(value) = text(tag) {
            fields.insert(name.to_owned(), json!(value));
        }
    }

    if let (Some(latitude), Some(longitude)) = (
        coordinate(&exif, Tag::GPSLatitude, Tag::GPSLatitudeRef, "S"),
        coordinate(&exif, Tag::GPSLongitude, Tag::GPSLongitudeRef, "W"),
    ) {
        fields.insert("latitude".to_owned(), json!(latitude));
        fields.insert("longitude".to_owned(), json!(longitude));
    }

    fields
}

fn coordinate(exif: &exif::Exif, tag: exif::Tag, reference: exif::Tag, negative: &str) -> Option<f64> {
    let field = exif.get_field(tag, exif::In::PRIMARY)?;
    let exif::Value::Rational(parts) = &field.value else {
        return None;
    };
    let [degrees, minutes, seconds] = parts.as_slice() else {
        return None;
    };

    let value = degrees.to_f64() + minutes.to_f64() / 60.0 + seconds.to_f64() / 3600.0;
    let sign = exif
        .get_field(reference, exif::In::PRIMARY)
        .map(|field| field.display_value().to_string())
        .is_some_and(|reference| reference.contains(negative));

    Some(if sign { -value } else { value })
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_dam_sdk::transformation::{Step, Transformation};

    fn png(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(width, height, Rgba(color)));
        encode(&image, OutputFormat::Png, 80).unwrap()
    }

    fn chain(input: &str) -> Vec<Operations> {
        Transformation::parse(input)
            .unwrap()
            .steps
            .into_iter()
            .map(|step| match step {
                Step::Operations(operations) => operations,
                Step::Preset(_) => panic!("no presets in these tests"),
            })
            .collect()
    }

    fn render_png(source: &[u8], input: &str) -> Rendition {
        render(source, &chain(input), FormatChoice::Fixed(OutputFormat::Png), 80, 5000).unwrap()
    }

    #[test]
    fn the_device_pixel_ratio_scales_dimensions() {
        assert_eq!(scaled_dimensions(&chain("w_100,dpr_1.5")[0]), (Some(150), None));
        assert_eq!(scaled_dimensions(&chain("h_40")[0]), (None, Some(40)));
    }

    #[test]
    fn gravity_places_boxes_inside_larger_ones() {
        assert_eq!(offset(Gravity::Center, (100, 100), (50, 20)), (25, 40));
        assert_eq!(offset(Gravity::NorthWest, (100, 100), (50, 20)), (0, 0));
        assert_eq!(offset(Gravity::SouthEast, (100, 100), (50, 20)), (50, 80));
    }

    #[test]
    fn it_analyzes_dimensions_and_color() {
        let analysis = analyze(&png(40, 20, [255, 0, 0, 255])).unwrap();

        assert_eq!((analysis.width, analysis.height), (40, 20));
        assert_eq!(analysis.dominant_color, "#ff0000");
        assert!(analysis.has_alpha);
    }

    #[test]
    fn scaling_with_one_side_keeps_the_aspect_ratio() {
        let rendition = render_png(&png(400, 200, [0, 0, 0, 255]), "w_100");

        assert_eq!((rendition.width, rendition.height), (100, 50));
    }

    #[test]
    fn scaling_with_both_sides_distorts() {
        let rendition = render_png(&png(400, 200, [0, 0, 0, 255]), "w_100,h_100");

        assert_eq!((rendition.width, rendition.height), (100, 100));
    }

    #[test]
    fn fit_and_limit_stay_inside_the_box() {
        let source = png(400, 200, [0, 0, 0, 255]);

        let fit = render_png(&source, "c_fit,w_100,h_100");
        let limit = render_png(&source, "c_limit,w_1000,h_1000");

        assert_eq!((fit.width, fit.height), (100, 50));
        assert_eq!((limit.width, limit.height), (400, 200));
    }

    #[test]
    fn fill_covers_the_box_exactly() {
        let rendition = render_png(&png(400, 200, [0, 0, 0, 255]), "c_fill,w_100,h_100,g_west");

        assert_eq!((rendition.width, rendition.height), (100, 100));
    }

    #[test]
    fn pad_letterboxes_with_the_background() {
        let rendition = render_png(&png(400, 200, [0, 0, 0, 255]), "c_pad,w_100,h_100,b_rgb:ff0000");
        let (image, _) = decode(&rendition.bytes).unwrap();

        assert_eq!(image.dimensions(), (100, 100));
        assert_eq!(image.get_pixel(50, 2).0, [255, 0, 0, 255]);
        assert_eq!(image.get_pixel(50, 50).0, [0, 0, 0, 255]);
    }

    #[test]
    fn crop_extracts_a_region_without_scaling() {
        let rendition = render_png(&png(400, 200, [0, 0, 0, 255]), "c_crop,w_50,h_60,x_10,y_10");

        assert_eq!((rendition.width, rendition.height), (50, 60));
    }

    #[test]
    fn an_aspect_ratio_alone_crops_the_original() {
        let rendition = render_png(&png(400, 200, [0, 0, 0, 255]), "ar_1:1");

        assert_eq!((rendition.width, rendition.height), (200, 200));
    }

    #[test]
    fn the_device_pixel_ratio_multiplies_the_size() {
        let rendition = render_png(&png(400, 200, [0, 0, 0, 255]), "w_100,dpr_2");

        assert_eq!(rendition.width, 200);
    }

    #[test]
    fn rotation_swaps_the_sides() {
        let rendition = render_png(&png(40, 20, [0, 0, 0, 255]), "a_90");

        assert_eq!((rendition.width, rendition.height), (20, 40));
    }

    #[test]
    fn grayscale_removes_color() {
        let rendition = render_png(&png(10, 10, [255, 0, 0, 255]), "e_grayscale");
        let (image, _) = decode(&rendition.bytes).unwrap();
        let [r, g, b, _] = image.get_pixel(5, 5).0;

        assert!(r == g && g == b);
    }

    #[test]
    fn it_refuses_outputs_over_the_limit() {
        let result = render(
            &png(10, 10, [0, 0, 0, 255]),
            &chain("w_3000,dpr_2"),
            FormatChoice::Fixed(OutputFormat::Png),
            80,
            5000,
        );

        assert!(matches!(result, Err(ImagingError::TooLarge(5000))));
    }

    #[test]
    fn it_encodes_every_output_format() {
        let source = png(16, 16, [10, 20, 30, 255]);

        for format in [
            OutputFormat::Jpeg,
            OutputFormat::Png,
            OutputFormat::Webp,
            OutputFormat::Avif,
            OutputFormat::Gif,
        ] {
            let rendition = render(&source, &[], FormatChoice::Fixed(format), 80, 5000).unwrap();
            let guessed = image::guess_format(&rendition.bytes).unwrap();

            assert_eq!(guessed.extensions_str()[0], format.extension(), "{format:?}");
        }
    }

    #[test]
    fn auto_format_keeps_transparency() {
        assert_eq!(
            FormatChoice::Auto { accepts_webp: true }.resolve(true),
            OutputFormat::Webp
        );
        assert_eq!(
            FormatChoice::Auto { accepts_webp: false }.resolve(true),
            OutputFormat::Png
        );
        assert_eq!(
            FormatChoice::Auto { accepts_webp: true }.resolve(false),
            OutputFormat::Jpeg
        );
    }

    #[test]
    fn garbage_fails_to_decode() {
        assert!(matches!(analyze(b"not an image"), Err(ImagingError::Decode(_))));
    }
}
