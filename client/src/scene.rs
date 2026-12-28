//! What the main loop needs to draw a place and walk around it.
use crate::geometry::Batch;
use crate::look::Look;
use hill_game::walk::Field;
use macroquad::prelude::*;

pub struct Scene {
    pub field: Field,
    /// Lit by the sun and shade material.
    pub mesh: Batch,
    /// Lit the same way, but too far off to cast shadows.
    pub backdrop: Batch,
    /// Drawn at full brightness.
    pub glow: Batch,
    /// Sparks and fireflies that drift. Onkeion has pollen instead.
    pub motes: Vec<crate::region::air::Mote>,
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
