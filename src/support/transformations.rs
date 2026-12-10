//! Cloudinary-style transformation strings, such as `c_fill,g_north,w_400,h_300/e_grayscale`.
//!
//! A transformation is a chain of components separated by `/`. Each component is either a named
//! preset (`t_thumbnail`) or a comma-separated list of parameters applied together. Parsing
//! normalizes a component's parameters into one canonical order, so equivalent URLs share a
//! single cached rendition.

use std::collections::HashMap;
use std::fmt;

use laravel::errors::Status;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

/// The largest width or height any parameter may name, before the configured limit applies.
const HARD_DIMENSION_LIMIT: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Status)]
#[error("{0}")]
#[status(422)]
pub struct InvalidTransformation(pub String);

fn invalid(message: impl Into<String>) -> InvalidTransformation {
    InvalidTransformation(message.into())
}

/// Serializes as its canonical string. Its [`Step`]s serialize as objects, the shape the
/// transformation editor works with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Transformation {
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Preset(String),
    Operations(Operations),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Operations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gravity: Option<Gravity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<AspectRatio>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<u32>,
    /// The device pixel ratio in tenths, so `dpr_1.5` is `15`.
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "serialize_dpr")]
    pub dpr: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<Angle>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Effect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<Rgb>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<Quality>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Crop {
    Scale,
    Fit,
    Limit,
    Fill,
    Pad,
    Crop,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Gravity {
    #[default]
    Center,
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AspectRatio {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Angle {
    Rotate90,
    Rotate180,
    Rotate270,
    FlipHorizontal,
    FlipVertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Grayscale,
    Negate,
    Blur(u16),
    Sharpen(u16),
    Brightness(i16),
    Contrast(i16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub [u8; 3]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Auto,
    Value(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Auto,
    Jpg,
    Png,
    Webp,
    Avif,
    Gif,
}

impl Transformation {
    /// Parses a transformation string, where an empty string is no transformation.
    pub fn parse(input: &str) -> Result<Self, InvalidTransformation> {
        let components: Vec<&str> = input.split('/').filter(|part| !part.is_empty()).collect();

        Self::from_components(&components)
    }

    pub fn from_components(components: &[&str]) -> Result<Self, InvalidTransformation> {
        if components.len() > 10 {
            return Err(invalid("A transformation may chain at most 10 components."));
        }

        let steps = components
            .iter()
            .map(|component| Step::parse(component))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self { steps })
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Whether every component names a preset, which delivery allows without a signature.
    pub fn is_presets_only(&self) -> bool {
        self.steps.iter().all(|step| matches!(step, Step::Preset(_)))
    }

    pub fn preset_names(&self) -> Vec<&str> {
        self.steps
            .iter()
            .filter_map(|step| match step {
                Step::Preset(name) => Some(name.as_str()),
                Step::Operations(_) => None,
            })
            .collect()
    }

    /// The output format the chain's own steps fix, where later steps win; `f_auto` fixes none.
    pub fn fixed_format(&self) -> Option<Format> {
        self.steps
            .iter()
            .rev()
            .find_map(|step| match step {
                Step::Operations(operations) => operations.format,
                Step::Preset(_) => None,
            })
            .filter(|format| *format != Format::Auto)
    }

    /// Fails when the chain names a preset, which presets themselves may not do.
    pub fn without_presets(self) -> Result<Self, InvalidTransformation> {
        if self.preset_names().is_empty() {
            Ok(self)
        } else {
            Err(invalid("A preset can't use another preset."))
        }
    }

    /// Replaces each preset with its operations, giving the chain the image pipeline runs.
    pub fn resolve(&self, presets: &HashMap<String, Transformation>) -> Result<Vec<Operations>, InvalidTransformation> {
        let mut operations = Vec::new();

        for step in &self.steps {
            match step {
                Step::Operations(step) => operations.push(step.clone()),
                Step::Preset(name) => {
                    let preset = presets
                        .get(name)
                        .ok_or_else(|| invalid(format!("The preset \"{name}\" doesn't exist.")))?;
                    for inner in &preset.steps {
                        match inner {
                            Step::Operations(step) => operations.push(step.clone()),
                            Step::Preset(_) => return Err(invalid("A preset can't use another preset.")),
                        }
                    }
                }
            }
        }

        Ok(operations)
    }
}

impl fmt::Display for Transformation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.steps.iter().map(ToString::to_string).collect();
        f.write_str(&parts.join("/"))
    }
}

impl Step {
    fn parse(component: &str) -> Result<Self, InvalidTransformation> {
        let params: Vec<&str> = component.split(',').collect();

        if let Some(preset) = params.iter().find_map(|param| param.strip_prefix("t_")) {
            if params.len() > 1 {
                return Err(invalid("A preset (t_) must be the only parameter in its component."));
            }
            if !is_preset_name(preset) {
                return Err(invalid(format!("\"{preset}\" isn't a valid preset name.")));
            }
            return Ok(Step::Preset(preset.to_owned()));
        }

        let mut operations = Operations::default();
        for param in params {
            operations.apply(param)?;
        }

        Ok(Step::Operations(operations))
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Step::Preset(name) => write!(f, "t_{name}"),
            Step::Operations(operations) => operations.fmt(f),
        }
    }
}

/// Whether `name` may name a preset: lowercase letters, digits, dashes, and underscores.
pub fn is_preset_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

impl Operations {
    fn apply(&mut self, param: &str) -> Result<(), InvalidTransformation> {
        let (key, value) = param
            .split_once('_')
            .ok_or_else(|| invalid(format!("\"{param}\" isn't a transformation parameter.")))?;

        match key {
            "w" => self.width = Some(dimension(key, value)?),
            "h" => self.height = Some(dimension(key, value)?),
            "x" => self.x = Some(dimension(key, value)?),
            "y" => self.y = Some(dimension(key, value)?),
            "c" => self.crop = Some(Crop::parse(value)?),
            "g" => self.gravity = Some(Gravity::parse(value)?),
            "ar" => self.aspect_ratio = Some(AspectRatio::parse(value)?),
            "dpr" => self.dpr = Some(parse_dpr(value)?),
            "a" => self.angle = Some(Angle::parse(value)?),
            "e" => self.effects.push(Effect::parse(value)?),
            "b" => self.background = Some(Rgb::parse(value)?),
            "q" => self.quality = Some(Quality::parse(value)?),
            "f" => self.format = Some(Format::parse(value)?),
            _ => return Err(invalid(format!("\"{key}_\" isn't a supported parameter."))),
        }

        Ok(())
    }

    /// The width and height after the device pixel ratio.
    pub fn scaled_dimensions(&self) -> (Option<u32>, Option<u32>) {
        let dpr = f64::from(self.dpr.unwrap_or(10)) / 10.0;
        let scale = |value: u32| ((f64::from(value) * dpr).round() as u32).max(1);

        (self.width.map(scale), self.height.map(scale))
    }
}

impl fmt::Display for Operations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut params = Vec::new();

        if let Some(crop) = self.crop {
            params.push(format!("c_{}", crop.name()));
        }
        if let Some(gravity) = self.gravity {
            params.push(format!("g_{}", gravity.name()));
        }
        if let Some(ratio) = self.aspect_ratio {
            params.push(format!("ar_{ratio}"));
        }
        if let Some(width) = self.width {
            params.push(format!("w_{width}"));
        }
        if let Some(height) = self.height {
            params.push(format!("h_{height}"));
        }
        if let Some(x) = self.x {
            params.push(format!("x_{x}"));
        }
        if let Some(y) = self.y {
            params.push(format!("y_{y}"));
        }
        if let Some(dpr) = self.dpr {
            params.push(if dpr % 10 == 0 {
                format!("dpr_{}", dpr / 10)
            } else {
                format!("dpr_{}.{}", dpr / 10, dpr % 10)
            });
        }
        if let Some(angle) = self.angle {
            params.push(format!("a_{}", angle.name()));
        }
        for effect in &self.effects {
            params.push(format!("e_{effect}"));
        }
        if let Some(background) = self.background {
            params.push(format!("b_rgb:{background}"));
        }
        if let Some(quality) = self.quality {
            params.push(match quality {
                Quality::Auto => "q_auto".to_owned(),
                Quality::Value(value) => format!("q_{value}"),
            });
        }
        if let Some(format) = self.format {
            params.push(format!("f_{}", format.name()));
        }

        f.write_str(&params.join(","))
    }
}

fn dimension(key: &str, value: &str) -> Result<u32, InvalidTransformation> {
    let parsed: u32 = value
        .parse()
        .map_err(|_| invalid(format!("{key}_ needs a whole number of pixels, not \"{value}\".")))?;

    if parsed == 0 || parsed > HARD_DIMENSION_LIMIT {
        return Err(invalid(format!("{key}_ must be between 1 and {HARD_DIMENSION_LIMIT}.")));
    }

    Ok(parsed)
}

fn parse_dpr(value: &str) -> Result<u8, InvalidTransformation> {
    let parsed: f64 = value
        .parse()
        .map_err(|_| invalid(format!("dpr_ needs a number, not \"{value}\".")))?;

    if !(0.5..=4.0).contains(&parsed) {
        return Err(invalid("dpr_ must be between 0.5 and 4."));
    }

    Ok((parsed * 10.0).round() as u8)
}

impl Crop {
    fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        Ok(match value {
            "scale" => Crop::Scale,
            "fit" => Crop::Fit,
            "limit" => Crop::Limit,
            "fill" => Crop::Fill,
            "pad" => Crop::Pad,
            "crop" => Crop::Crop,
            _ => return Err(invalid(format!("\"{value}\" isn't a crop mode."))),
        })
    }

    fn name(self) -> &'static str {
        match self {
            Crop::Scale => "scale",
            Crop::Fit => "fit",
            Crop::Limit => "limit",
            Crop::Fill => "fill",
            Crop::Pad => "pad",
            Crop::Crop => "crop",
        }
    }
}

impl Gravity {
    fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        Ok(match value {
            "center" => Gravity::Center,
            "north" => Gravity::North,
            "south" => Gravity::South,
            "east" => Gravity::East,
            "west" => Gravity::West,
            "north_east" => Gravity::NorthEast,
            "north_west" => Gravity::NorthWest,
            "south_east" => Gravity::SouthEast,
            "south_west" => Gravity::SouthWest,
            _ => return Err(invalid(format!("\"{value}\" isn't a gravity."))),
        })
    }

    fn name(self) -> &'static str {
        match self {
            Gravity::Center => "center",
            Gravity::North => "north",
            Gravity::South => "south",
            Gravity::East => "east",
            Gravity::West => "west",
            Gravity::NorthEast => "north_east",
            Gravity::NorthWest => "north_west",
            Gravity::SouthEast => "south_east",
            Gravity::SouthWest => "south_west",
        }
    }

    /// Where a box of `inner` size sits inside a box of `outer` size.
    pub fn offset(self, outer: (u32, u32), inner: (u32, u32)) -> (u32, u32) {
        let free_x = outer.0.saturating_sub(inner.0);
        let free_y = outer.1.saturating_sub(inner.1);

        let x = match self {
            Gravity::West | Gravity::NorthWest | Gravity::SouthWest => 0,
            Gravity::East | Gravity::NorthEast | Gravity::SouthEast => free_x,
            _ => free_x / 2,
        };
        let y = match self {
            Gravity::North | Gravity::NorthEast | Gravity::NorthWest => 0,
            Gravity::South | Gravity::SouthEast | Gravity::SouthWest => free_y,
            _ => free_y / 2,
        };

        (x, y)
    }
}

impl AspectRatio {
    fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        let error = || invalid(format!("ar_ needs a ratio like 16:9 or 1.5, not \"{value}\"."));

        let (width, height) = match value.split_once(':') {
            Some((width, height)) => (
                width.parse::<u32>().map_err(|_| error())?,
                height.parse::<u32>().map_err(|_| error())?,
            ),
            None => {
                let ratio: f64 = value.parse().map_err(|_| error())?;
                ((ratio * 100.0).round() as u32, 100)
            }
        };

        if width == 0 || height == 0 || width > 1000 || height > 1000 {
            return Err(error());
        }

        let divisor = gcd(width, height);
        Ok(AspectRatio {
            width: width / divisor,
            height: height / divisor,
        })
    }
}

impl fmt::Display for AspectRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.width, self.height)
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

impl Angle {
    fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        Ok(match value {
            "90" | "-270" => Angle::Rotate90,
            "180" | "-180" => Angle::Rotate180,
            "270" | "-90" => Angle::Rotate270,
            "hflip" => Angle::FlipHorizontal,
            "vflip" => Angle::FlipVertical,
            _ => {
                return Err(invalid(format!(
                    "a_ takes 90, 180, 270, hflip, or vflip, not \"{value}\"."
                )));
            }
        })
    }

    fn name(self) -> &'static str {
        match self {
            Angle::Rotate90 => "90",
            Angle::Rotate180 => "180",
            Angle::Rotate270 => "270",
            Angle::FlipHorizontal => "hflip",
            Angle::FlipVertical => "vflip",
        }
    }
}

impl Effect {
    fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        let (name, argument) = match value.split_once(':') {
            Some((name, argument)) => (name, Some(argument)),
            None => (value, None),
        };

        let number = |default: i32, min: i32, max: i32| -> Result<i32, InvalidTransformation> {
            let Some(argument) = argument else {
                return Ok(default);
            };
            let parsed: i32 = argument
                .parse()
                .map_err(|_| invalid(format!("e_{name} needs a whole number, not \"{argument}\".")))?;
            if !(min..=max).contains(&parsed) {
                return Err(invalid(format!("e_{name} must be between {min} and {max}.")));
            }
            Ok(parsed)
        };

        Ok(match name {
            "grayscale" => Effect::Grayscale,
            "negate" => Effect::Negate,
            "blur" => Effect::Blur(number(100, 1, 2000)? as u16),
            "sharpen" => Effect::Sharpen(number(100, 1, 2000)? as u16),
            "brightness" => Effect::Brightness(number(20, -99, 100)? as i16),
            "contrast" => Effect::Contrast(number(20, -100, 100)? as i16),
            _ => return Err(invalid(format!("\"{name}\" isn't a supported effect."))),
        })
    }

    /// The effect's name and its value, for those that take one.
    fn parts(self) -> (&'static str, Option<i32>) {
        match self {
            Effect::Grayscale => ("grayscale", None),
            Effect::Negate => ("negate", None),
            Effect::Blur(value) => ("blur", Some(i32::from(value))),
            Effect::Sharpen(value) => ("sharpen", Some(i32::from(value))),
            Effect::Brightness(value) => ("brightness", Some(i32::from(value))),
            Effect::Contrast(value) => ("contrast", Some(i32::from(value))),
        }
    }
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.parts() {
            (name, Some(value)) => write!(f, "{name}:{value}"),
            (name, None) => f.write_str(name),
        }
    }
}

impl Rgb {
    pub const WHITE: Rgb = Rgb([255, 255, 255]);

    fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        match value {
            "white" => return Ok(Rgb::WHITE),
            "black" => return Ok(Rgb([0, 0, 0])),
            _ => {}
        }

        let hex = value.strip_prefix("rgb:").unwrap_or(value);
        let error = || invalid(format!("b_ needs a color like rgb:ff0000, not \"{value}\"."));
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(error());
        }

        let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&hex[range], 16).map_err(|_| error());
        Ok(Rgb([channel(0..2)?, channel(2..4)?, channel(4..6)?]))
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Rgb([r, g, b]) = self;
        write!(f, "{r:02x}{g:02x}{b:02x}")
    }
}

impl Quality {
    fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        if value == "auto" {
            return Ok(Quality::Auto);
        }

        match value.parse::<u8>() {
            Ok(quality @ 1..=100) => Ok(Quality::Value(quality)),
            _ => Err(invalid(format!(
                "q_ takes auto or a number from 1 to 100, not \"{value}\"."
            ))),
        }
    }

    pub fn value(self) -> u8 {
        match self {
            Quality::Auto => 80,
            Quality::Value(value) => value,
        }
    }
}

impl Format {
    pub fn parse(value: &str) -> Result<Self, InvalidTransformation> {
        Self::from_extension(value)
            .or((value == "auto").then_some(Format::Auto))
            .ok_or_else(|| invalid(format!("\"{value}\" isn't a supported output format.")))
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        Some(match extension.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => Format::Jpg,
            "png" => Format::Png,
            "webp" => Format::Webp,
            "avif" => Format::Avif,
            "gif" => Format::Gif,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Format::Auto => "auto",
            Format::Jpg => "jpg",
            Format::Png => "png",
            Format::Webp => "webp",
            Format::Avif => "avif",
            Format::Gif => "gif",
        }
    }
}

impl Serialize for Transformation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl Serialize for Step {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Step::Preset(name) => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("preset", name)?;
                map.end()
            }
            Step::Operations(operations) => operations.serialize(serializer),
        }
    }
}

fn serialize_dpr<S: Serializer>(dpr: &Option<u8>, serializer: S) -> Result<S::Ok, S::Error> {
    match dpr {
        Some(dpr) => serializer.serialize_f64(f64::from(*dpr) / 10.0),
        None => serializer.serialize_none(),
    }
}

impl Serialize for AspectRatio {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl Serialize for Angle {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl Serialize for Effect {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (name, value) = self.parts();
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("effect", name)?;
        if let Some(value) = value {
            map.serialize_entry("value", &value)?;
        }
        map.end()
    }
}

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl Serialize for Quality {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Quality::Auto => serializer.serialize_str("auto"),
            Quality::Value(value) => serializer.serialize_u8(*value),
        }
    }
}

/// The output format and quality a chain asks for, where later components win.
pub fn output_settings(operations: &[Operations]) -> (Option<Format>, Option<Quality>) {
    let format = operations.iter().rev().find_map(|operations| operations.format);
    let quality = operations.iter().rev().find_map(|operations| operations.quality);

    (format, quality)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn operations(input: &str) -> Operations {
        match Transformation::parse(input).unwrap().steps.remove(0) {
            Step::Operations(operations) => operations,
            Step::Preset(name) => panic!("expected operations, got preset {name}"),
        }
    }

    #[test]
    fn it_parses_a_resize_with_crop_and_gravity() {
        let parsed = operations("w_400,h_300,c_fill,g_north_east");

        assert_eq!(parsed.width, Some(400));
        assert_eq!(parsed.height, Some(300));
        assert_eq!(parsed.crop, Some(Crop::Fill));
        assert_eq!(parsed.gravity, Some(Gravity::NorthEast));
    }

    #[test]
    fn equivalent_transformations_share_one_canonical_form() {
        let first = Transformation::parse("w_400,h_300,c_fill").unwrap();
        let second = Transformation::parse("c_fill,h_300,w_400").unwrap();

        assert_eq!(first.to_string(), "c_fill,w_400,h_300");
        assert_eq!(first.to_string(), second.to_string());
    }

    #[test]
    fn chained_components_keep_their_order() {
        let parsed = Transformation::parse("w_200/e_grayscale/t_thumb").unwrap();

        assert_eq!(parsed.steps.len(), 3);
        assert_eq!(parsed.to_string(), "w_200/e_grayscale/t_thumb");
        assert!(!parsed.is_presets_only());
        assert_eq!(parsed.preset_names(), ["thumb"]);
    }

    #[test]
    fn it_parses_effects_with_and_without_arguments() {
        let parsed = operations("e_blur:300,e_grayscale,e_brightness:-20");

        assert_eq!(
            parsed.effects,
            [Effect::Blur(300), Effect::Grayscale, Effect::Brightness(-20)]
        );
        assert_eq!(parsed.to_string(), "e_blur:300,e_grayscale,e_brightness:-20");
    }

    #[test]
    fn it_reduces_aspect_ratios() {
        assert_eq!(
            operations("ar_16:9").aspect_ratio,
            Some(AspectRatio { width: 16, height: 9 })
        );
        assert_eq!(
            operations("ar_1.5").aspect_ratio,
            Some(AspectRatio { width: 3, height: 2 })
        );
        assert_eq!(operations("ar_4:2").to_string(), "ar_2:1");
    }

    #[test]
    fn it_formats_the_device_pixel_ratio() {
        assert_eq!(operations("w_100,dpr_2.0").to_string(), "w_100,dpr_2");
        assert_eq!(operations("w_100,dpr_1.5").to_string(), "w_100,dpr_1.5");
        assert_eq!(operations("w_100,dpr_1.5").scaled_dimensions(), (Some(150), None));
    }

    #[test]
    fn it_parses_backgrounds_quality_and_format() {
        let parsed = operations("b_rgb:FF8800,q_75,f_webp");

        assert_eq!(parsed.background, Some(Rgb([255, 136, 0])));
        assert_eq!(parsed.quality, Some(Quality::Value(75)));
        assert_eq!(parsed.format, Some(Format::Webp));
        assert_eq!(parsed.to_string(), "b_rgb:ff8800,q_75,f_webp");
    }

    #[test]
    fn it_rejects_invalid_parameters() {
        for input in [
            "w_0",
            "w_abc",
            "w_20000",
            "c_stretch",
            "g_up",
            "q_0",
            "q_101",
            "dpr_9",
            "e_explode",
            "e_blur:0",
            "b_rgb:12",
            "a_45",
            "z_1",
            "nonsense",
            "t_thumb,w_100",
            "t_Bad Name",
        ] {
            assert!(Transformation::parse(input).is_err(), "{input} should be invalid");
        }
    }

    #[test]
    fn it_limits_how_many_components_a_chain_has() {
        let chain = ["w_10"; 11].join("/");

        assert!(Transformation::parse(&chain).is_err());
    }

    #[test]
    fn an_empty_string_is_no_transformation() {
        let parsed = Transformation::parse("").unwrap();

        assert!(parsed.is_empty());
        assert_eq!(parsed.to_string(), "");
    }

    #[test]
    fn resolving_replaces_presets_with_their_operations() {
        let presets = HashMap::from([("thumb".to_owned(), Transformation::parse("c_fill,w_100,h_100").unwrap())]);
        let parsed = Transformation::parse("t_thumb/e_grayscale").unwrap();

        let resolved = parsed.resolve(&presets).unwrap();

        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].width, Some(100));
        assert_eq!(resolved[1].effects, [Effect::Grayscale]);
    }

    #[test]
    fn resolving_fails_for_unknown_presets() {
        let parsed = Transformation::parse("t_missing").unwrap();

        assert!(parsed.resolve(&HashMap::new()).is_err());
    }

    #[test]
    fn later_components_set_the_output_format_and_quality() {
        let parsed = Transformation::parse("f_png,q_40/w_10,f_webp").unwrap();
        let resolved = parsed.resolve(&HashMap::new()).unwrap();

        assert_eq!(
            output_settings(&resolved),
            (Some(Format::Webp), Some(Quality::Value(40)))
        );
    }

    #[test]
    fn steps_serialize_as_the_editor_shape() {
        let parsed = Transformation::parse(
            "t_thumb/c_fill,g_north,ar_16:9,w_400,dpr_1.5,a_hflip,e_blur:300,e_grayscale,b_rgb:ff8800,q_auto,f_webp",
        )
        .unwrap();

        assert_eq!(
            serde_json::to_value(&parsed.steps).unwrap(),
            serde_json::json!([
                { "preset": "thumb" },
                {
                    "crop": "fill",
                    "gravity": "north",
                    "aspect_ratio": "16:9",
                    "width": 400,
                    "dpr": 1.5,
                    "angle": "hflip",
                    "effects": [{ "effect": "blur", "value": 300 }, { "effect": "grayscale" }],
                    "background": "ff8800",
                    "quality": "auto",
                    "format": "webp",
                },
            ])
        );
    }

    #[test]
    fn a_transformation_serializes_as_its_canonical_string() {
        let parsed = Transformation::parse("h_50,w_100/t_thumb").unwrap();

        assert_eq!(serde_json::to_value(&parsed).unwrap(), "w_100,h_50/t_thumb");
    }

    #[test]
    fn the_last_step_with_a_format_fixes_it() {
        let fixed = |input: &str| Transformation::parse(input).unwrap().fixed_format();

        assert_eq!(fixed("f_png/w_10,f_webp/e_grayscale"), Some(Format::Webp));
        assert_eq!(fixed("f_png/f_auto"), None);
        assert_eq!(fixed("w_10/t_card"), None);
    }

    #[test]
    fn presets_can_be_refused() {
        assert!(Transformation::parse("w_10").unwrap().without_presets().is_ok());
        assert!(
            Transformation::parse("w_10/t_thumb")
                .unwrap()
                .without_presets()
                .is_err()
        );
    }

    #[test]
    fn gravity_places_boxes_inside_larger_ones() {
        assert_eq!(Gravity::Center.offset((100, 100), (50, 20)), (25, 40));
        assert_eq!(Gravity::NorthWest.offset((100, 100), (50, 20)), (0, 0));
        assert_eq!(Gravity::SouthEast.offset((100, 100), (50, 20)), (50, 80));
    }
}
