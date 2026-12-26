//! Carbon motion durations (seconds) for use with `ctx.animate_bool_with_time`.
pub const FAST_01: f32 = 0.070;
pub const FAST_02: f32 = 0.110;
pub const MODERATE_01: f32 = 0.150;
pub const MODERATE_02: f32 = 0.240;
pub const SLOW_01: f32 = 0.400;
pub const SLOW_02: f32 = 0.700;

/// Carbon "standard productive" easing (cubic-bezier 0.2, 0, 0.38, 0.9), approximated for t in 0..1.
pub fn standard_productive(t: f32) -> f32 {
    cubic_bezier(0.2, 0.0, 0.38, 0.9, t)
}

/// Carbon "entrance productive" easing (0, 0, 0.38, 0.9).
pub fn entrance_productive(t: f32) -> f32 {
    cubic_bezier(0.0, 0.0, 0.38, 0.9, t)
}

/// Carbon "exit productive" easing (0.2, 0, 1, 0.9).
pub fn exit_productive(t: f32) -> f32 {
    cubic_bezier(0.2, 0.0, 1.0, 0.9, t)
}

/// Evaluates a CSS-style cubic-bezier easing at `x` (0..1) with Newton + bisection.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let bez = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    let mut t = x;
    for _ in 0..16 {
        let bx = bez(x1, x2, t);
        if (bx - x).abs() < 1e-4 {
            break;
        }
        if bx < x {
            lo = t;
        } else {
            hi = t;
        }
        t = 0.5 * (lo + hi);
    }
    bez(y1, y2, t)
}
