//! Motion helpers. Everything is frame-rate independent (dt based).
#![allow(dead_code)]

/// Exponential approach: `1 - e^(-rate·dt)` of the way to the target each frame.
pub fn approach(current: f32, target: f32, dt: f32, rate: f32) -> f32 {
    let k = 1.0 - (-rate * dt).exp();
    current + (target - current) * k
}

pub fn approach_vec2(current: egui::Vec2, target: egui::Vec2, dt: f32, rate: f32) -> egui::Vec2 {
    egui::vec2(
        approach(current.x, target.x, dt, rate),
        approach(current.y, target.y, dt, rate),
    )
}

/// Semi-implicit Euler spring with critically-damping-friendly defaults.
pub fn spring(
    current: f32,
    velocity: f32,
    target: f32,
    dt: f32,
    stiffness: f32,
    damping: f32,
) -> (f32, f32) {
    let force = (target - current) * stiffness - velocity * damping;
    let velocity = velocity + force * dt;
    (current + velocity * dt, velocity)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
}

impl Spring {
    pub fn new(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }

    pub fn step(&mut self, target: f32, dt: f32, stiffness: f32, damping: f32) {
        let (v, vel) = spring(self.value, self.velocity, target, dt, stiffness, damping);
        self.value = v;
        self.velocity = vel;
    }

    pub fn settled(&self, target: f32) -> bool {
        (self.value - target).abs() < 0.001 && self.velocity.abs() < 0.001
    }
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_out_expo(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        1.0
    } else {
        1.0 - 2f32.powf(-10.0 * t)
    }
}

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.4;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Wraps a time-based angle before converting it to `f32` or evaluating trig.
/// Keeping the phase small avoids precision loss after long app uptimes.
pub fn phase(time: f64, angular_speed: f64, offset: f64) -> f32 {
    let angle = time.mul_add(angular_speed, offset);
    if angle.is_finite() {
        angle.rem_euclid(std::f64::consts::TAU) as f32
    } else {
        0.0
    }
}

/// Small triangle wave in 0..1 used for breathing highlights.
pub fn breathe(time: f64, period: f64) -> f32 {
    if !time.is_finite() || !period.is_finite() || period <= 0.0 {
        return 0.5;
    }
    let p = (time.rem_euclid(period) / period) as f32;
    (p * std::f32::consts::TAU).sin() * 0.5 + 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_stays_bounded_after_extreme_uptime() {
        for time in [0.0, 1.0e6, 1.0e9, 1.0e12, -1.0e12] {
            let phase = phase(time, 0.22, 1.9);
            assert!(phase.is_finite());
            assert!((0.0..std::f32::consts::TAU).contains(&phase));
        }
    }

    #[test]
    fn phase_handles_non_finite_angles() {
        assert_eq!(phase(f64::INFINITY, 1.0, 0.0), 0.0);
        assert_eq!(phase(1.0, f64::INFINITY, 0.0), 0.0);
    }

    #[test]
    fn breathe_handles_long_uptime_and_invalid_periods() {
        assert!(breathe(1.0e12, 2.2).is_finite());
        assert_eq!(breathe(1.0, 0.0), 0.5);
    }
}
