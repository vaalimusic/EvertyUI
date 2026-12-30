//! Lazy, memory-bounded decorative wave asset cache for the Everty Design System.
//!
//! Generates crisp, anti-aliased crimson-rose wave ribbons (`hero_wave_dark`,
//! `ambient_bottom_dark`, `hero_wave_light`, `ambient_bottom_light`) once per
//! `(asset_id, target_size)` and caches them under a strict 8 MiB memory budget.
//!
//! - Zero external image-decoding dependencies.
//! - Zero animation timers or per-frame rasterization.
//! - Disabling decorative effects clears cached textures and returns `None`.

use std::collections::HashMap;
use std::sync::Arc;

/// Hard memory budget for cached decorative textures (8 MiB target at FHD).
pub const MAX_DECORATIVE_CACHE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DecorativeAssetId {
    HeroWaveDark,
    AmbientBottomDark,
    HeroWaveLight,
    AmbientBottomLight,
}

#[derive(Clone, Debug)]
pub struct CachedDecorativeTexture {
    pub width: u32,
    pub height: u32,
    /// Straight-alpha RGBA8 pixels.
    pub rgba: Arc<[u8]>,
    pub bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CacheKey {
    asset: DecorativeAssetId,
    width: u32,
    height: u32,
}

#[derive(Clone, Debug)]
struct CacheEntry {
    texture: CachedDecorativeTexture,
    last_used: u64,
}

#[derive(Debug)]
pub struct DecorativeAssetCache {
    enabled: bool,
    max_bytes: usize,
    total_bytes: usize,
    clock: u64,
    entries: HashMap<CacheKey, CacheEntry>,
}

impl Default for DecorativeAssetCache {
    fn default() -> Self {
        Self::new(true, MAX_DECORATIVE_CACHE_BYTES)
    }
}

impl DecorativeAssetCache {
    pub fn new(enabled: bool, max_bytes: usize) -> Self {
        Self {
            enabled,
            max_bytes: max_bytes.max(64 * 1024),
            total_bytes: 0,
            clock: 0,
            entries: HashMap::new(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Toggle "Декоративные эффекты". Disabling releases cached texture memory immediately.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.clear();
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.total_bytes = 0;
    }

    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Lazily retrieve or synthesize a cached decorative texture at the requested pixel size.
    /// Dimensions are clamped so a single texture never exceeds the cache budget.
    pub fn get_or_generate(
        &mut self,
        asset: DecorativeAssetId,
        width: u32,
        height: u32,
    ) -> Option<CachedDecorativeTexture> {
        if !self.enabled || width == 0 || height == 0 {
            return None;
        }
        // Quantize to 16px buckets to avoid cache churn during smooth window resizing,
        // and clamp to keep memory well under 8 MiB.
        let qw = ((width + 15) / 16 * 16).clamp(64, 1280);
        let qh = ((height + 15) / 16 * 16).clamp(48, 512);
        let key = CacheKey {
            asset,
            width: qw,
            height: qh,
        };

        self.clock = self.clock.wrapping_add(1);
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.last_used = self.clock;
            return Some(entry.texture.clone());
        }

        let texture = synthesize_wave(asset, qw, qh);
        let needed = texture.bytes;
        if needed > self.max_bytes {
            return None;
        }
        while self.total_bytes + needed > self.max_bytes && !self.entries.is_empty() {
            if let Some(oldest_key) = self
                .entries
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(k, _)| *k)
            {
                if let Some(removed) = self.entries.remove(&oldest_key) {
                    self.total_bytes = self.total_bytes.saturating_sub(removed.texture.bytes);
                }
            } else {
                break;
            }
        }

        self.total_bytes += needed;
        self.entries.insert(
            key,
            CacheEntry {
                texture: texture.clone(),
                last_used: self.clock,
            },
        );
        Some(texture)
    }
}

/// Synthesize a smooth, layered crimson-rose abstract wave ribbon with soft glow
/// and full edge feathering (alpha -> 0 at all boundaries).
fn synthesize_wave(asset: DecorativeAssetId, width: u32, height: u32) -> CachedDecorativeTexture {
    let w = width as usize;
    let h = height as usize;
    let mut rgba = vec![0u8; w * h * 4];
    let inv_w = 1.0 / (w.max(1) as f32);
    let inv_h = 1.0 / (h.max(1) as f32);

    let (is_hero, is_dark) = match asset {
        DecorativeAssetId::HeroWaveDark => (true, true),
        DecorativeAssetId::AmbientBottomDark => (false, true),
        DecorativeAssetId::HeroWaveLight => (true, false),
        DecorativeAssetId::AmbientBottomLight => (false, false),
    };

    let (r_core, g_core, b_core): (f32, f32, f32) = if is_dark {
        (255.0, 66.0, 109.0) // #FF426D
    } else {
        (223.0, 38.0, 80.0) // #DF2650
    };
    let (r_deep, g_deep, b_deep): (f32, f32, f32) = if is_dark {
        (165.0, 26.0, 68.0)
    } else {
        (236.0, 92.0, 128.0)
    };
    let global_intensity = if is_dark { 1.0 } else { 0.42 };

    for y in 0..h {
        let v = y as f32 * inv_h;
        // Edge feather vertically so there is never a hard clipping line
        let edge_v = (v * 5.0).min(1.0) * ((1.0 - v) * 4.0).min(1.0);
        for x in 0..w {
            let u = x as f32 * inv_w;
            let (fade_x, wave_y1, wave_y2, glow_spread) = if is_hero {
                // Hero wave rises gracefully on the right side of the Quick Connect card
                let fade = ((u - 0.12) / 0.35).clamp(0.0, 1.0) * ((1.0 - u) * 5.0).min(1.0);
                let y1 = 0.62 - 0.28 * (u * 3.8).sin() - 0.14 * (u * 1.9).cos();
                let y2 = 0.72 - 0.22 * (u * 3.1 + 0.8).sin() - 0.10 * (u * 2.4).cos();
                (fade, y1, y2, 0.16)
            } else {
                // Ambient bottom wave sweeps softly along the lower edge
                let fade = (u * 3.5).min(1.0) * ((1.0 - u) * 3.5).min(1.0);
                let y1 = 0.68 + 0.14 * (u * 4.2 + 0.4).sin();
                let y2 = 0.78 + 0.10 * (u * 2.9 - 0.6).cos();
                (fade, y1, y2, 0.22)
            };

            let d1 = (v - wave_y1).abs();
            let d2 = (v - wave_y2).abs();
            let ribbon1 = (-((d1 / 0.028).powi(2))).exp();
            let ribbon2 = (-((d2 / 0.042).powi(2))).exp() * 0.55;
            let glow = (-((d1.min(d2) / glow_spread).powi(2))).exp() * 0.34;

            let alpha_f = ((ribbon1 * 0.58 + ribbon2 * 0.38 + glow) * fade_x * edge_v * global_intensity)
                .clamp(0.0, 0.88);
            if alpha_f < 0.004 {
                continue;
            }
            let core_mix = (ribbon1 + ribbon2 * 0.5).clamp(0.0, 1.0);
            let r = r_deep + (r_core - r_deep) * core_mix;
            let g = g_deep + (g_core - g_deep) * core_mix;
            let b = b_deep + (b_core - b_deep) * core_mix;

            let idx = (y * w + x) * 4;
            rgba[idx] = r.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = b.round().clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = (alpha_f * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    let bytes = rgba.len();
    CachedDecorativeTexture {
        width,
        height,
        rgba: Arc::from(rgba),
        bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_hits_and_stays_under_8_mib_budget() {
        let mut cache = DecorativeAssetCache::default();
        let t1 = cache
            .get_or_generate(DecorativeAssetId::HeroWaveDark, 480, 180)
            .unwrap();
        let ptr1 = Arc::as_ptr(&t1.rgba);
        let t2 = cache
            .get_or_generate(DecorativeAssetId::HeroWaveDark, 480, 180)
            .unwrap();
        assert_eq!(ptr1, Arc::as_ptr(&t2.rgba), "second lookup must hit cache");

        let _ = cache.get_or_generate(DecorativeAssetId::AmbientBottomDark, 1280, 200);
        let _ = cache.get_or_generate(DecorativeAssetId::HeroWaveLight, 480, 180);
        let _ = cache.get_or_generate(DecorativeAssetId::AmbientBottomLight, 1280, 200);
        assert!(cache.total_bytes() <= MAX_DECORATIVE_CACHE_BYTES);
    }

    #[test]
    fn disabling_decorative_effects_clears_memory_and_returns_none() {
        let mut cache = DecorativeAssetCache::default();
        assert!(cache
            .get_or_generate(DecorativeAssetId::HeroWaveDark, 320, 140)
            .is_some());
        assert!(cache.total_bytes() > 0);
        cache.set_enabled(false);
        assert_eq!(cache.total_bytes(), 0);
        assert!(cache
            .get_or_generate(DecorativeAssetId::HeroWaveDark, 320, 140)
            .is_none());
    }
}
