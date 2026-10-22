//! The displays' colour palette: the bright core of each hue on the FCOM's PFD figure (DSC-31-20-20-10,
//! p2281, 400 dpi) [measured]. The colour meanings are common to the CDS (DSC-31-40-10, p2593-2594).
//! Display-specific shades (the PFD's sky, ground and scale backgrounds) stay with their display.
use crate::draw::Rgba;

pub const WHITE: Rgba = [1.0, 1.0, 1.0, 1.0];
pub const YELLOW: Rgba = [252.0 / 255.0, 252.0 / 255.0, 13.0 / 255.0, 1.0];
pub const AMBER: Rgba = [229.0 / 255.0, 152.0 / 255.0, 27.0 / 255.0, 1.0];
pub const GREEN: Rgba = [26.0 / 255.0, 236.0 / 255.0, 26.0 / 255.0, 1.0];
pub const RED: Rgba = [249.0 / 255.0, 0.0, 6.0 / 255.0, 1.0];
/// Bright core of the baro setting and the altitude target on p2281.
pub const CYAN: Rgba = [48.0 / 255.0, 212.0 / 255.0, 204.0 / 255.0, 1.0];
pub const BLACK: Rgba = [0.0, 0.0, 0.0, 1.0];
/// Managed targets and constraints (p2281's managed speed target, bright core).
pub const MAGENTA: Rgba = [230.0 / 255.0, 40.0 / 255.0, 230.0 / 255.0, 1.0];

/// A colour at a fraction of its brightness (a pulsing indication's dim phase).
pub fn dim(c: Rgba, k: f32) -> Rgba {
    [c[0] * k, c[1] * k, c[2] * k, c[3]]
}
