//! What the main loop needs to draw a place and walk around it.
use crate::geometry::{Batch, Tiles};
use crate::look::Look;
use hill_game::walk::Field;
use macroquad::prelude::*;

pub struct Scene {
    pub field: Field,
    /// Lit by the sun and shade material.
    pub mesh: Batch,
    /// Regions cut their ground and what stands on it into squares instead,
    /// lit the same way, so that only what is in view is drawn.
    pub tiles: Tiles,
    pub glow_tiles: Tiles,
    /// How far off small plants are still drawn, where the scene is tiled.
    pub detail: f32,
    /// Lit the same way, but too far off to cast shadows.
    pub backdrop: Batch,
    /// Drawn at full brightness.
    pub glow: Batch,
    /// Sparks and fireflies that drift. Onkeion has pollen instead.
    pub motes: Vec<crate::region::air::Mote>,
    /// Parts of residents that move a little. Only Onkeion has any so far.
    pub movers: Vec<crate::onkeion::life::Mover>,
    /// Gods the art placed here, by model name, and where each stands.
    pub people: Vec<(String, Vec3)>,
    pub sky: Batch,
    pub shadows: Texture2D,
    pub look: Look,
    /// Which way the walker first faces: turn and tilt in radians.
    pub facing: (f32, f32),
    /// Onkeion has pollen in the air and an offering on the altar.
    pub home: bool,
    /// Names the preview picture.
    pub name: String,
}
