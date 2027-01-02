//! Dependency-free gameplay rules used by The Last Riven.

/// A normalized direction retained while the player is stationary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Direction {
    pub x: f32,
    pub y: f32,
}

impl Direction {
    pub const UP: Self = Self { x: 0.0, y: 1.0 };

    /// Converts movement input into a normalized direction.
    ///
    /// Returns None for zero-length input so callers can retain their
    /// previous facing direction.
    pub fn from_movement(x: f32, y: f32) -> Option<Self> {
        let length_squared = x.mul_add(x, y * y);
        if !length_squared.is_finite() || length_squared <= f32::EPSILON {
            return None;
        }

        let inverse_length = length_squared.sqrt().recip();
        Some(Self {
            x: x * inverse_length,
            y: y * inverse_length,
        })
    }

    /// Returns whether a target offset is inside the attack range and
    /// forward-facing cone.
    pub fn can_hit(self, offset_x: f32, offset_y: f32, range: f32, minimum_dot: f32) -> bool {
        let distance_squared = offset_x.mul_add(offset_x, offset_y * offset_y);
        if !distance_squared.is_finite()
            || distance_squared <= 0.0
            || range < 0.0
            || distance_squared > range * range
        {
            return false;
        }

        let alignment = self.x.mul_add(offset_x, self.y * offset_y) / distance_squared.sqrt();
        alignment >= minimum_dot
    }
}

#[cfg(test)]
mod tests {
    use super::Direction;

    #[test]
    fn movement_direction_is_normalized() {
        let direction = Direction::from_movement(3.0, 4.0).expect("non-zero movement");
        assert!((direction.x - 0.6).abs() < f32::EPSILON);
        assert!((direction.y - 0.8).abs() < f32::EPSILON);
    }

    #[test]
    fn zero_movement_preserves_the_previous_facing() {
        let previous = Direction::from_movement(-1.0, 0.0).unwrap();
        let updated = Direction::from_movement(0.0, 0.0).unwrap_or(previous);
        assert_eq!(updated, previous);
    }

    #[test]
    fn attack_hits_targets_inside_the_forward_cone_and_range() {
        assert!(Direction::UP.can_hit(10.0, 20.0, 40.0, 0.35));
    }

    #[test]
    fn attack_does_not_hit_targets_behind_the_player() {
        assert!(!Direction::UP.can_hit(0.0, -10.0, 40.0, 0.35));
    }

    #[test]
    fn attack_does_not_hit_targets_outside_its_range() {
        assert!(!Direction::UP.can_hit(0.0, 41.0, 40.0, 0.35));
    }

    #[test]
    fn attack_does_not_hit_targets_outside_its_forward_cone() {
        assert!(!Direction::UP.can_hit(30.0, 10.0, 40.0, 0.35));
    }
}
