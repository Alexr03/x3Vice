//! Menyoo DX12 — Live Visual Preview PNG Cards (`menyooStuff/Previews/{vehicles,weapons,peds,props,weathers}/*.png`).
//!
//! Decodes real external 8-bit RGB/RGBA PNGs via `postfx::load_png_backdrop` (using the
//! workspace's existing `zlib-rs` dependency) with an in-memory thumbnail cache (zero per-frame
//! disk I/O), and supports live in-game viewport snapping to save new `.png` previews directly
//! into `menyooStuff/Previews/`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::postfx::load_png_backdrop;

pub const PREVIEW_W: usize = 320;
pub const PREVIEW_H: usize = 180;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PreviewKind {
    Vehicle,
    Weapon,
    Ped,
    Prop,
    Weather,
}

impl PreviewKind {
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Vehicle => "vehicles",
            Self::Weapon => "weapons",
            Self::Ped => "peds",
            Self::Prop => "props",
            Self::Weather => "weathers",
        }
    }

    pub const fn header_label(self) -> &'static str {
        match self {
            Self::Vehicle => "VEHICLE PREVIEW",
            Self::Weapon => "ARMORY PREVIEW",
            Self::Ped => "PED / MODEL PREVIEW",
            Self::Prop => "SPOONER PROP PREVIEW",
            Self::Weather => "WEATHER PREVIEW",
        }
    }
}

/// Descriptor for the currently highlighted menu item's floating PNG preview card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewSpec {
    pub kind: PreviewKind,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub exact_slug: String,
    pub hash_hex: String,
    pub category_slug: String,
}

/// Normalizes any display name (`"Apex '95 Bison 900"`, `"Bikes & Cycles"`) into a clean
/// lowercase filesystem slug (`"apex_gtr_coupe"`).
pub fn slugify(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_us = true;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_us = false;
        } else if !prev_us {
            out.push('_');
            prev_us = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}

/// Maps Menyoo's live vehicle category label (`"Bikes & Cycles"`, `"Cars"`, `"Helicopters"`, ...)
/// + optional vehicle name hints onto the best studio preview PNG slug.
pub fn vehicle_category_slug(category: &str, name: &str) -> &'static str {
    let c = category.to_ascii_lowercase();
    let n = name.to_ascii_lowercase();
    if c.contains("bike") || c.contains("cycle") {
        return "bikes";
    }
    if c.contains("boat") || c.contains("water") {
        return "boats";
    }
    if c.contains("heli") {
        return "helicopters";
    }
    if c.contains("plane") || c.contains("air") || c.contains("jet") {
        return "planes";
    }
    if n.contains("bison")
        || n.contains("truck")
        || n.contains("pickup")
        || n.contains("rancher")
        || n.contains("sandking")
        || n.contains("yosemite")
        || n.contains("bobcat")
        || n.contains("sadler")
        || n.contains("mule")
        || n.contains("benson")
        || n.contains("phantom")
        || n.contains("hauler")
        || n.contains("packer")
        || n.contains("pounder")
        || n.contains("flatbed")
        || n.contains("caracara")
        || n.contains("kamacho")
    {
        return "trucks";
    }
    if n.contains("police")
        || n.contains("sheriff")
        || n.contains("ambulance")
        || n.contains("fire")
        || n.contains("fbi")
        || n.contains("riot")
        || n.contains("cruiser")
        || n.contains("interceptor")
    {
        return "emergency";
    }
    if n.contains("granger")
        || n.contains("cavalcade")
        || n.contains("baller")
        || n.contains("jubilee")
        || n.contains("mesa")
        || n.contains("dubsta")
        || n.contains("patriot")
        || n.contains("landstalker")
        || n.contains("gresley")
        || n.contains("serrano")
        || n.contains("van")
        || n.contains("burrito")
        || n.contains("rumpo")
        || n.contains("speedo")
    {
        return "suv";
    }
    if n.contains("gauntlet")
        || n.contains("dominator")
        || n.contains("dukes")
        || n.contains("sabre")
        || n.contains("vigero")
        || n.contains("stallion")
        || n.contains("ruiner")
        || n.contains("phoenix")
        || n.contains("buccaneer")
        || n.contains("tampa")
        || n.contains("tulip")
    {
        return "muscle";
    }
    if n.contains("cheetah")
        || n.contains("infernus")
        || n.contains("banshee")
        || n.contains("turismo")
        || n.contains("comet")
        || n.contains("coquette")
        || n.contains("zentorno")
        || n.contains("adder")
        || n.contains("osiris")
        || n.contains("entity")
        || n.contains("bullet")
        || n.contains("vacca")
        || n.contains("monroe")
    {
        return "super";
    }
    if c.contains("trailer") || c.contains("train") || c.contains("comm") {
        return "commercial";
    }
    "cars"
}

/// Maps weapon category label (`"Pistols"`, `"Assault Rifles"`, ...) to preview PNG slug.
pub fn weapon_category_slug(category: &str) -> &'static str {
    let c = category.to_ascii_lowercase();
    if c.contains("pistol") {
        "pistols"
    } else if c.contains("smg") || c.contains("machine") {
        "smgs"
    } else if c.contains("shotgun") {
        "shotguns"
    } else if c.contains("sniper") {
        "snipers"
    } else if c.contains("heavy") {
        "heavy"
    } else if c.contains("throw") {
        "throwables"
    } else if c.contains("melee") {
        "melee"
    } else {
        "rifles"
    }
}

/// Maps weather name (`"High Pressure"`, `"Thunder"`, `"Fog"`, ...) to atmospheric preview PNG slug.
pub fn weather_category_slug(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if n.contains("thunder") || n.contains("storm") || n.contains("hurricane") || n.contains("squall") {
        "thunder"
    } else if n.contains("rain") || n.contains("drizzle") || n.contains("shower") || n.contains("monsoon") {
        "rain"
    } else if n.contains("fog") || n.contains("mist") || n.contains("smog") || n.contains("haze") {
        "fog"
    } else if n.contains("cloud") || n.contains("overcast") {
        "clouds"
    } else if n.contains("night") || n.contains("dusk") || n.contains("neon") || n.contains("dark") {
        "night"
    } else if n.contains("sun") || n.contains("clear") || n.contains("high pressure") || n.contains("heat") {
        "sunny"
    } else {
        "default"
    }
}

/// Bounded in-memory RGBA (`0xFFRRGGBB`) thumbnail cache for `menyooStuff/Previews/*.png`.
#[derive(Default)]
pub struct PreviewCache {
    entries: HashMap<PathBuf, Option<Vec<u32>>>,
}

impl PreviewCache {
    const MAX_ENTRIES: usize = 64;

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Resolves the highest-priority existing PNG for `spec`:
    /// 1. `Previews/<folder>/<exact_slug>.png`
    /// 2. `Previews/<folder>/<hash_hex>.png`
    /// 3. `Previews/<folder>/<category_slug>.png`
    /// 4. `Previews/<folder>/default.png`
    pub fn resolve(&mut self, stuff_dir: &Path, spec: &PreviewSpec) -> Option<&[u32]> {
        let base = stuff_dir.join("Previews").join(spec.kind.folder());
        let mut candidates = Vec::<PathBuf>::with_capacity(4);
        if !spec.exact_slug.is_empty() {
            candidates.push(base.join(format!("{}.png", spec.exact_slug)));
        }
        if !spec.hash_hex.is_empty() {
            candidates.push(base.join(format!("{}.png", spec.hash_hex)));
        }
        if !spec.category_slug.is_empty() {
            candidates.push(base.join(format!("{}.png", spec.category_slug)));
        }
        candidates.push(base.join("default.png"));

        let chosen = candidates.into_iter().find(|p| {
            if let Some(cached) = self.entries.get(p) {
                cached.is_some()
            } else {
                p.is_file()
            }
        })?;

        if !self.entries.contains_key(&chosen) {
            if self.entries.len() >= Self::MAX_ENTRIES {
                self.entries.clear();
            }
            let decoded = load_png_backdrop(&chosen, PREVIEW_W, PREVIEW_H);
            self.entries.insert(chosen.clone(), decoded);
        }
        self.entries.get(&chosen)?.as_deref()
    }
}

/// Encodes an RGBA8 image (`w * h * 4` bytes) to a valid compressed `.png` file using `zlib-rs`
/// (zero extra crate dependencies!). Used by live preview snapping.
pub fn write_rgba_png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    if rgba.len() < (w as usize) * (h as usize) * 4 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "RGBA buffer smaller than w*h*4",
        ));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let stride = (w as usize) * 4;
    let mut raw = Vec::with_capacity((stride + 1) * (h as usize));
    for y in 0..h as usize {
        raw.push(0u8); // Filter type 0 (None)
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }

    let mut compressed = vec![0u8; zlib_rs::compress_bound(raw.len())];
    let (idat, _rc) = zlib_rs::compress_slice(&mut compressed, &raw, zlib_rs::DeflateConfig::new(6));

    let mut out = Vec::with_capacity(idat.len() + 128);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&w.to_be_bytes());
    ihdr[4..8].copy_from_slice(&h.to_be_bytes());
    ihdr[8] = 8; // 8-bit
    ihdr[9] = 6; // RGBA
    push_png_chunk(&mut out, b"IHDR", &ihdr);
    push_png_chunk(&mut out, b"IDAT", idat);
    push_png_chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out)
}

fn push_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(payload);
    let mut crc = 0xFFFF_FFFFu32;
    for &b in kind.iter().chain(payload.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_encode_decode_and_preview_cache_roundtrip() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path().join("Previews").join("vehicles");
        let path = dir.join("apex_truck.png");
        let mut rgba = vec![0u8; 32 * 18 * 4];
        for i in 0..(32 * 18) {
            rgba[i * 4] = 20;
            rgba[i * 4 + 1] = 220;
            rgba[i * 4 + 2] = 245;
            rgba[i * 4 + 3] = 255;
        }
        write_rgba_png(&path, 32, 18, &rgba).expect("write png");

        let mut cache = PreviewCache::default();
        let spec = PreviewSpec {
            kind: PreviewKind::Vehicle,
            title: "Apex Truck".into(),
            subtitle: "Trucks".into(),
            badge: "TRUCKS".into(),
            exact_slug: slugify("Apex Truck"),
            hash_hex: "deadbeef".into(),
            category_slug: vehicle_category_slug("Cars", "Apex Truck").into(),
        };
        assert_eq!(spec.exact_slug, "apex_truck");
        assert_eq!(spec.category_slug, "trucks");
        let px = cache.resolve(tmp.path(), &spec).expect("decoded preview");
        assert_eq!(px.len(), PREVIEW_W * PREVIEW_H);
        let center = px[(PREVIEW_H / 2) * PREVIEW_W + (PREVIEW_W / 2)];
        assert_eq!((center >> 16) & 0xFF, 20);
        assert_eq!((center >> 8) & 0xFF, 220);
        assert_eq!(center & 0xFF, 245);
    }
}
