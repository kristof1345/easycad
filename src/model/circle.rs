use crate::model::Point2;
use crate::{DrawingState, Mode, State};

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Circle {
    pub center: Point2,
    pub radius: f64,
    pub thickness: f32,
    pub selected: bool,
    pub del: bool,
    pub is_drawing: bool,
}

impl Circle {
    pub fn new(center: Point2, radius: f64) -> Self {
        Self {
            center,
            radius,
            thickness: 1.0,
            is_drawing: false,
            del: false,
            selected: false,
        }
    }

    pub fn diameter(&self) -> f64 {
        self.radius * 2.0
    }

    pub fn circumference(&self) -> f64 {
        std::f64::consts::TAU * self.radius
    }

    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius.powi(2)
    }

    pub fn distance_to(&self, point: Point2) -> f64 {
        (self.center.distance_to(point) - self.radius).abs()
    }

    pub fn set_radius_from_point(&mut self, point: Point2) -> bool {
        self.set_radius(self.center.distance_to(point))
    }

    pub fn move_circle(&mut self, dx: f64, dy: f64) {
        self.center = self.center.translated(-dx, -dy)
    }

    pub fn quadrant_points(&self) -> [Point2; 4] {
        [
            self.center.translated(0.0, self.radius),
            self.center.translated(-self.radius, 0.0),
            self.center.translated(0.0, -self.radius),
            self.center.translated(self.radius, 0.0),
        ]
    }

    pub fn snap_points(&self) -> [Point2; 5] {
        let [top, left, bottom, right] = self.quadrant_points();

        [top, left, bottom, right, self.center]
    }

    pub fn set_radius(&mut self, radius: f64) -> bool {
        if !radius.is_finite() || radius < 0.0 {
            return false;
        }

        self.radius = radius;

        true
    }
}

pub trait CircleOps {
    fn add_circle(&mut self, center: Point2, radius: f64, is_drawing: bool);

    fn update_circle(&mut self, position: Point2, is_drawing: bool);
    fn cancel_drawing_circle(&mut self);
    fn unselect_circles(&mut self);
}

impl<'a> CircleOps for State<'a> {
    fn add_circle(&mut self, center: Point2, radius: f64, is_drawing: bool) {
        let mut circle = Circle::new(center, radius);
        circle.is_drawing = is_drawing;

        self.document.circles.push(circle);

        if is_drawing {
            self.active_circle_index = Some(self.document.circles.len() - 1);
        }

        self.update_circle_instance_buffer();
    }

    fn update_circle(&mut self, position: Point2, is_drawing: bool) {
        let Some(index) = self.active_circle_index else {
            return;
        };

        let Some(circle) = self.document.circles.get_mut(index) else {
            return;
        };

        if !circle.set_radius_from_point(position) {
            return;
        }

        circle.is_drawing = is_drawing;

        if !is_drawing {
            self.active_circle_index = None;
        }
        self.update_circle_instance_buffer();
    }

    fn cancel_drawing_circle(&mut self) {
        self.document.circles.pop();
        self.drawing_state = DrawingState::Idle;
        self.mode = Mode::Normal;
        self.update_circle_instance_buffer();
    }

    fn unselect_circles(&mut self) {
        for circle in &mut self.document.circles {
            if circle.selected {
                circle.selected = false;
            }
        }

        self.update_circle_instance_buffer();
    }
}

#[cfg(test)]
mod tests {
    use crate::model::test_utils::assert_approx_eq;

    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn creates_circle() {
        let center = Point2::new(10.0, 20.0);
        let circle = Circle::new(center, 5.0);

        assert_eq!(circle.center, center);
        assert_eq!(circle.radius, 5.0);
        assert!(!circle.selected);
        assert!(!circle.is_drawing);
    }

    #[test]
    fn calculates_diameter() {
        let circle = Circle::new(Point2::ORIGIN, 5.0);

        assert_eq!(circle.diameter(), 10.0);
    }

    #[test]
    fn calculates_circumference() {
        let circle = Circle::new(Point2::ORIGIN, 5.0);

        assert!((circle.circumference() - 10.0 * PI).abs() < 1e-10);
    }

    #[test]
    fn calculates_area() {
        let circle = Circle::new(Point2::ORIGIN, 5.0);

        assert!((circle.area() - 25.0 * PI).abs() < 1e-10);
    }

    #[test]
    fn sets_radius_from_point() {
        let mut circle = Circle::new(Point2::ORIGIN, 0.0);

        assert!(circle.set_radius_from_point(Point2::new(3.0, 4.0)));
        assert_eq!(circle.radius, 5.0);
    }

    #[test]
    fn rejects_invalid_radii() {
        let mut circle = Circle::new(Point2::ORIGIN, 10.0);

        assert!(!circle.set_radius(-10.0));
        assert!(!circle.set_radius(f64::NAN));
        assert!(!circle.set_radius(f64::INFINITY));

        assert_eq!(circle.radius, 10.0);
    }

    #[test]
    fn calculates_quadrant_points() {
        let circle = Circle::new(Point2::new(10.0, 20.0), 5.0);

        assert_eq!(
            circle.quadrant_points(),
            [
                Point2::new(10.0, 25.0),
                Point2::new(5.0, 20.0),
                Point2::new(10.0, 15.0),
                Point2::new(15.0, 20.0),
            ]
        );
    }

    #[test]
    fn snap_points_include_center() {
        let circle = Circle::new(Point2::new(10.0, 20.0), 5.0);

        assert!(circle.snap_points().contains(&circle.center));
    }

    #[test]
    fn calculates_distance_to_circumference() {
        let circle = Circle::new(Point2::ORIGIN, 10.0);

        assert_eq!(circle.distance_to(Point2::ORIGIN), 10.0);
        assert_eq!(circle.distance_to(Point2::new(8.0, 0.0)), 2.0);
        assert_eq!(circle.distance_to(Point2::new(10.0, 0.0)), 0.0);
        assert_eq!(circle.distance_to(Point2::new(12.0, 0.0)), 2.0);
    }

    #[test]
    fn preserves_precision_at_large_coordinates() {
        let center = Point2::new(10_000_000.0, 0.0);
        let mut circle = Circle::new(center, 0.0);

        circle.set_radius_from_point(Point2::new(10_000_000.001, 0.0));

        assert!((circle.radius - 0.001).abs() < 1e-9);
    }

    #[test]
    fn moving_preserves_radius() {
        let center = Point2::ORIGIN;
        let mut circle = Circle::new(center, 4.0);

        circle.move_circle(5.0, 5.0);

        assert_ne!(circle.center, center);
        assert_eq!(circle.radius, 4.0);
    }

    #[test]
    fn moving_preserves_area() {
        let center = Point2::ORIGIN;
        let mut circle = Circle::new(center, 4.0);
        let area = circle.area();

        circle.move_circle(5.0, 5.0);

        assert_ne!(circle.center, center);
        assert_eq!(circle.area(), area);
    }

    #[test]
    fn quadrants_lie_on_circumference() {
        let center = Point2::ORIGIN;
        let circle = Circle::new(center, 4.0);

        for quadrant in circle.quadrant_points() {
            assert_eq!(circle.center.distance_to(quadrant), circle.radius);
        }
    }

    #[test]
    fn distance_to_quadrants_is_zero() {
        let center = Point2::ORIGIN;
        let circle = Circle::new(center, 4.0);

        for quadrant in circle.quadrant_points() {
            assert_approx_eq(circle.distance_to(quadrant), 0.0);
        }
    }

    #[test]
    fn zero_radius() {
        let center = Point2::ORIGIN;
        let mut circle = Circle::new(center, 0.0);

        assert_eq!(circle.radius, 0.0);
        assert_eq!(circle.circumference(), 0.0);
        assert_eq!(circle.area(), 0.0);
        for quadrant in circle.quadrant_points() {
            assert_eq!(circle.center.distance_to(quadrant), 0.0);
        }

        assert!(circle.set_radius(10.0));
    }
}
