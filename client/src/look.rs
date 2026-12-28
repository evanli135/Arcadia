//! What makes a place look like itself: sun, shade, lamps, haze, sky and lens.
//! The defaults are Onkeion at golden hour. Other regions fill these in from
//! the settings saved beside their models.
use macroquad::prelude::*;

/// How many lamps the paint shader adds up. Keep in step with paint.frag.
pub const LAMPS: usize = 24;

/// Paint for one band of light: pigment times `scale`, plus `lift`.
#[derive(Clone, Copy)]
pub struct Tone {
    pub scale: Vec3,
    pub lift: Vec3,
}

/// A local light that brightens surfaces near it, in sun or shade.
#[derive(Clone, Copy)]
pub struct Lamp {
    pub at: Vec3,
    pub color: Vec3,
    /// Full strength inside `near`, fading to nothing at `far`.
    pub near: f32,
    pub far: f32,
    pub strength: f32,
    /// Fades with the square of the falloff, for a tighter pool of light.
    pub tight: bool,
}

/// Color painted into the scene itself at startup, strongest at `at`.
#[derive(Clone, Copy)]
pub struct Warmth {
    pub at: Vec3,
    pub reach: f32,
    pub color: u32,
    pub most: f32,
}

/// Tint painted into the scene that grows with distance from the middle of
/// the map, up to the most a given point may take.
#[derive(Clone, Copy)]
pub struct Haze {
    pub color: u32,
    pub start: f32,
    pub span: f32,
    pub most: fn(Vec3) -> f32,
}

/// Air that hides distant things, drawn per pixel from where the walker stands.
#[derive(Clone, Copy)]
pub struct Fog {
    pub color: Vec3,
    /// Nothing is hidden nearer than `start`. The most is hidden from `end`.
    pub start: f32,
    pub end: f32,
    pub most: f32,
    /// How thickly mist pools near the ground, and the height it reaches.
    pub mist: f32,
    pub mist_top: f32,
}

#[derive(Clone, Copy)]
pub struct Clouds {
    /// Cloud bodies near the horizon and overhead.
    pub low: Vec3,
    pub high: Vec3,
    /// Thin edges, and the rim that faces the sun.
    pub edge: Vec3,
    pub rim: Vec3,
}

#[derive(Clone, Copy)]
pub struct Sky {
    pub horizon: u32,
    pub middle: u32,
    pub top: u32,
    /// Blended in overhead by the sky shader.
    pub zenith: Vec3,
    /// Glow around the sun, and how strong it is at the sun itself.
    pub halo: u32,
    pub halo_most: f32,
    /// Angular radius of the sun disk in radians. Zero hides it.
    pub disk: f32,
    /// Brightness of the stars and the dust between them.
    pub stars: f32,
    /// The Lyra constellation.
    pub lyra: bool,
    pub clouds: Option<Clouds>,
}

#[derive(Clone)]
pub struct Look {
    /// Direction the light comes from. Shadows fall away from it.
    pub sun: Vec3,
    /// Where the sun is seen in the sky, which may differ from the light.
    pub sun_at: Vec3,
    pub lit: Tone,
    pub half: Tone,
    pub shade: Tone,
    /// Added to dark pigments in shade so they never go grey or black.
    pub shade_fill: Vec3,
    pub lamps: Vec<Lamp>,
    /// Zero adds a lamp's color flatly. One lets it light the surface's own color.
    pub lamp_paint: f32,
    pub warmth: Option<Warmth>,
    pub haze: Option<Haze>,
    pub fog: Option<Fog>,
    pub sky: Sky,
    /// Shown where nothing is drawn.
    pub clear: u32,
    /// Vertical field of view in radians.
    pub fov: f32,
    /// Moving water shimmers between these two colors.
    pub water: [Vec3; 2],
    /// Whether something at a point is near enough to cast a shadow.
    pub casts: fn(Vec3) -> bool,
    /// Width in meters of the square the shadow map covers.
    pub shadow_width: f32,
}

/// Direction of Onkeion's evening sun.
pub const ONKEION_SUN: Vec3 = vec3(0.35, 0.28, -1.);

impl Default for Look {
    fn default() -> Self {
        let sun = ONKEION_SUN;
        Self {
            sun,
            sun_at: sun,
            // Honey sunlight, rose half-tone and indigo shade.
            lit: Tone {
                scale: vec3(1.065, 1.025, 0.94),
                lift: vec3(0.028, 0.012, 0.002),
            },
            half: Tone {
                scale: vec3(0.88, 0.83, 0.92),
                lift: vec3(0.038, 0.028, 0.042),
            },
            shade: Tone {
                scale: vec3(0.68, 0.70, 0.87),
                lift: vec3(0.036, 0.036, 0.070),
            },
            shade_fill: vec3(0.012, 0.023, 0.033),
            // Amber light around the sacred sheaf and the gilded pediment.
            lamps: vec![
                Lamp {
                    at: vec3(-3.0, 2.6, -13.25),
                    color: vec3(0.47, 0.239, 0.041),
                    near: 0.3,
                    far: 3.35,
                    strength: 1.,
                    tight: true,
                },
                Lamp {
                    at: vec3(-3.0, 5.2, -12.75),
                    color: vec3(0.47, 0.239, 0.041),
                    near: 0.25,
                    far: 1.6,
                    strength: 0.72,
                    tight: false,
                },
            ],
            lamp_paint: 0.,
            fog: None,
            warmth: Some(Warmth {
                at: vec3(-3., 3., -12.5),
                reach: 5.5,
                color: 0xffce63,
                most: 0.82,
            }),
            haze: Some(Haze {
                color: 0xffabb8,
                start: 15.,
                span: 95.,
                most: crate::onkeion::light::haze,
            }),
            sky: Sky {
                horizon: 0xffb352,
                middle: 0xff719b,
                top: 0x367fd5,
                zenith: vec3(0.14, 0.13, 0.44),
                halo: 0xffdd70,
                halo_most: 1.32,
                disk: 0.0375,
                stars: 1.,
                lyra: true,
                clouds: Some(Clouds {
                    low: vec3(1.0, 0.64, 0.61),
                    high: vec3(0.55, 0.47, 0.80),
                    edge: vec3(1.0, 0.83, 0.62),
                    rim: vec3(1.0, 0.94, 0.72),
                }),
            },
            clear: 0xffc298,
            fov: 1.14,
            water: [vec3(0.22, 0.74, 0.76), vec3(1.0, 0.97, 0.71)],
            casts: crate::onkeion::light::casts,
            shadow_width: 120.,
        }
    }
}

impl Look {
    /// How far a shadow travels across the ground per meter of height.
    pub fn slope(&self) -> Vec2 {
        vec2(self.sun.x, self.sun.z) / self.sun.y
    }
}
