// Reserve the last quarter of the depth buffer for the distant backdrop.
// Separate near planes keep closely spaced temple surfaces distinguishable.
use macroquad::{camera::Camera, prelude::*, texture::RenderPass};
pub struct Layer(pub Camera3D, pub bool);
impl Camera for Layer {
    fn matrix(&self) -> Mat4 {
        let (scale, offset) = if self.1 { (0.24, 0.76) } else { (0.75, -0.25) };
        let mut range = Mat4::IDENTITY;
        range.z_axis.z = scale;
        range.w_axis.z = offset;
        range * self.0.matrix()
    }
    fn depth_enabled(&self) -> bool {
        true
    }
    fn render_pass(&self) -> Option<RenderPass> {
        self.0.render_pass()
    }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        self.0.viewport()
    }
}
