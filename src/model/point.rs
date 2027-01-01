#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

impl From<[f32; 2]> for Point2 {
    fn from(value: [f32; 2]) -> Self {
        Self::new(f64::from(value[0]), f64::from(value[1]))
    }
}

impl Point2 {
    pub const ORIGIN: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance_to(self, other: Self) -> f64 {
        let dx = other.x - self.x;
        let dy = other.y - self.y;

        dx.hypot(dy)
    }

    pub fn midpoint(self, other: Self) -> Self {
        Self {
            x: self.x.midpoint(other.x),
            y: self.y.midpoint(other.y),
        }
    }

    pub fn translated(self, dx: f64, dy: f64) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_point_is_origin() {
        assert_eq!(Point2::default(), Point2::ORIGIN);
    }

    #[test]
    fn calculates_distance() {
        let a = Point2::new(0.0, 0.0);
        let b = Point2::new(3.0, 4.0);

        assert!((a.distance_to(b) - 5.0).abs() < 1e-10);
    }

    #[test]
    fn distance_to_self_is_zero() {
        let point = Point2::new(12.0, 42.0);

        assert_eq!(point.distance_to(point), 0.0);
    }

    #[test]
    fn calculates_midpoint() {
        let a = Point2::new(0.0, 0.0);
        let b = Point2::new(10.0, 20.0);

        assert_eq!(a.midpoint(b), Point2::new(5.0, 10.0));
    }

    #[test]
    fn translates_point() {
        let point = Point2::new(10.0, 20.0);
        let translated = point.translated(5.0, -10.0);

        assert_eq!(translated, Point2::new(15.0, 10.0));
    }

    #[test]
    fn preserves_precision_at_large_coordinates() {
        let a = Point2::new(10_000_000.0, 0.0);
        let b = Point2::new(10_000_000.001, 0.0);

        assert!((a.distance_to(b) - 0.001).abs() < 1e-9);
    }

    #[test]
    fn distance_equals() {
        let a = Point2::new(20.0, 40.0);
        let b = Point2::new(10.0, -50.0);
        let c = Point2::new(-10.0, -30.0);

        assert_eq!(a.distance_to(b), b.distance_to(a));
        assert_eq!(b.distance_to(c), c.distance_to(b));
        assert_eq!(c.distance_to(a), a.distance_to(c));
    }

    #[test]
    fn midpoint_equals() {
        let a = Point2::new(20.0, 40.0);
        let b = Point2::new(10.0, -50.0);
        let c = Point2::new(-10.0, -30.0);

        assert_eq!(a.midpoint(b), b.midpoint(a));
        assert_eq!(b.midpoint(c), c.midpoint(b));
        assert_eq!(c.midpoint(a), a.midpoint(c));
    }

    #[test]
    fn translation_is_reversible() {
        let a = Point2::new(20.0, 40.0);
        let translated = a.translated(10.0, 20.0);

        assert_eq!(translated.translated(-10.0, -20.0), a);
    }

    #[test]
    fn translation_preserves_distance() {
        let a = Point2::new(20.0, 40.0);
        let b = Point2::new(30.0, 50.0);
        let dist = a.distance_to(b);

        let ax = a.translated(10.0, 30.0);
        let bx = b.translated(10.0, 30.0);
        let distx = ax.distance_to(bx);

        assert_eq!(dist, distx);
    }
}
