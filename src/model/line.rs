use crate::model::Point2;
use crate::{DrawLineMode, DrawingState, Mode, State};

// app line struct
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    // pub id: u64,
    pub start: Point2,
    pub end: Point2,
    pub thickness: f32,
    pub selected: bool,
    pub del: bool,
    pub is_drawing: bool,
}

impl Line {
    pub fn new(start: Point2, end: Point2) -> Self {
        Self {
            start,
            end,
            thickness: 1.0,
            selected: false,
            del: false,
            is_drawing: false,
        }
    }

    pub fn move_line(&mut self, dx: f64, dy: f64) {
        self.start = self.start.translated(-dx, -dy);
        self.end = self.end.translated(-dx, -dy);
    }

    pub fn set_length(&mut self, length: f64) -> bool {
        let current_length = self.length();

        if current_length == 0.0
            || !current_length.is_finite()
            || !length.is_finite()
            || length < 0.0
        {
            return false;
        }

        let dx = self.end.x - self.start.x;
        let dy = self.end.y - self.start.y;

        let direction_x = dx / current_length;
        let direction_y = dy / current_length;

        self.end = self
            .start
            .translated(direction_x * length, direction_y * length);

        true
    }

    pub fn length(&self) -> f64 {
        self.start.distance_to(self.end)
    }

    pub fn midpoint(&self) -> Point2 {
        self.start.midpoint(self.end)
    }
}

pub trait LineOps {
    fn add_line(&mut self, start: Point2, end: Point2, is_drawing_flag: bool);
    fn update_line(&mut self, position: Point2, is_drawing_flag: bool);
    fn cancel_drawing_line(&mut self);
    fn unselect_lines(&mut self);
}

// add offsets
impl<'a> LineOps for State<'a> {
    fn add_line(&mut self, start: Point2, end: Point2, is_drawing_flag: bool) {
        let mut line = Line::new(start, end);
        line.is_drawing = is_drawing_flag;

        self.document.lines.push(line);

        if is_drawing_flag {
            self.active_line_index = Some(self.document.lines.len() - 1);
        }

        self.update_instance_buffer();
    }

    fn update_line(&mut self, position: Point2, is_drawing_flag: bool) {
        let Some(index) = self.active_line_index else {
            return;
        };

        let Some(line) = self.document.lines.get_mut(index) else {
            return;
        };

        line.end = match self.mode {
            Mode::DrawLine(DrawLineMode::Normal) => position,

            Mode::DrawLine(DrawLineMode::Ortho) => {
                let dx = (position.x - line.start.x).abs();
                let dy = (position.y - line.start.y).abs();

                if dx > dy {
                    Point2::new(position.x, line.start.y)
                } else {
                    Point2::new(line.start.x, position.y)
                }
            }

            _ => return,
        };

        line.is_drawing = is_drawing_flag;

        if !is_drawing_flag {
            self.active_line_index = None;
        }

        self.update_instance_buffer();
    }

    // needs to be updated to fit for active lines index
    fn cancel_drawing_line(&mut self) {
        self.document.lines.pop();
        self.drawing_state = DrawingState::Idle;
        self.mode = Mode::Normal;
        self.update_instance_buffer();
    }

    fn unselect_lines(&mut self) {
        for line in &mut self.document.lines {
            if line.selected {
                line.selected = false;
            }
        }

        self.update_instance_buffer();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_line() {
        let start = Point2::new(10.0, 20.0);
        let end = Point2::new(30.0, 40.0);

        let line = Line::new(start, end);

        assert_eq!(line.start, start);
        assert_eq!(line.end, end);
        assert!(!line.selected);
        assert!(!line.is_drawing);
    }

    #[test]
    fn calculates_length() {
        let line = Line::new(Point2::ORIGIN, Point2::new(3.0, 4.0));

        assert!((line.length() - 5.0).abs() < 1e-10);
    }

    #[test]
    fn calculates_midpoint() {
        let line = Line::new(Point2::new(10.0, 20.0), Point2::new(30.0, 40.0));

        assert_eq!(line.midpoint(), Point2::new(20.0, 30.0));
    }

    #[test]
    fn changes_length_without_changing_direction() {
        let mut line = Line::new(Point2::ORIGIN, Point2::new(3.0, 4.0));

        assert!(line.set_length(10.0));

        assert_eq!(line.start, Point2::ORIGIN);
        assert!((line.end.x - 6.0).abs() < 1e-10);
        assert!((line.end.y - 8.0).abs() < 1e-10);
    }

    #[test]
    fn preserves_start_when_changing_length() {
        let mut line = Line::new(Point2::new(100.0, 200.0), Point2::new(110.0, 200.0));

        assert!(line.set_length(50.0));

        assert_eq!(line.start, Point2::new(100.0, 200.0));
        assert_eq!(line.end, Point2::new(150.0, 200.0));
    }

    #[test]
    fn rejects_length_change_without_direction() {
        let mut line = Line::new(Point2::ORIGIN, Point2::ORIGIN);

        assert!(!line.set_length(100.0));

        assert_eq!(line.start, Point2::ORIGIN);
        assert_eq!(line.end, Point2::ORIGIN);
    }

    #[test]
    fn rejects_invalid_lengths() {
        let mut line = Line::new(Point2::ORIGIN, Point2::new(10.0, 0.0));

        let original = line;

        assert!(!line.set_length(-10.0));
        assert!(!line.set_length(f64::NAN));
        assert!(!line.set_length(f64::INFINITY));

        assert_eq!(line, original);
    }

    #[test]
    fn does_not_round_length() {
        let line = Line::new(Point2::ORIGIN, Point2::new(1.0, 1.0));

        assert!((line.length() - std::f64::consts::SQRT_2).abs() < 1e-12);
    }

    #[test]
    fn preserves_precision_at_large_coordinates() {
        let line = Line::new(
            Point2::new(10_000_000.0, 0.0),
            Point2::new(10_000_000.001, 0.0),
        );

        assert!((line.length() - 0.001).abs() < 1e-9);
    }

    #[test]
    fn reversing_preserves_length() {
        let line = Line::new(Point2::ORIGIN, Point2::new(3.0, 4.0));
        let line2 = Line::new(Point2::new(3.0, 4.0), Point2::ORIGIN);

        assert_eq!(line.length(), line2.length());
    }

    #[test]
    fn midpoint_is_equidistant() {
        let line = Line::new(Point2::ORIGIN, Point2::new(3.0, 4.0));
        let mid = line.midpoint();

        assert_eq!(line.start.distance_to(mid), mid.distance_to(line.end));
        assert_eq!(line.start.distance_to(mid), line.length() / 2.0);
    }

    #[test]
    fn translation_preserves_len() {
        let mut line = Line::new(Point2::ORIGIN, Point2::new(3.0, 4.0));
        let len = line.length();

        line.move_line(10.0, 20.0);

        assert_ne!(line.start, Point2::ORIGIN);
        assert_eq!(line.length(), len);
    }

    #[test]
    fn changing_length_with_negative_direction() {
        let mut line = Line::new(Point2::new(10.0, 10.0), Point2::new(7.0, 6.0));
        line.set_length(10.0);

        assert_eq!(line.end, Point2::new(4.0, 2.0));
    }

    #[test]
    fn set_length_to_zero() {
        let mut line = Line::new(Point2::ORIGIN, Point2::new(5.0, 6.0));

        assert!(line.set_length(0.0));
        assert_eq!(line.end, Point2::ORIGIN);
        assert_eq!(line.start, Point2::ORIGIN);
        assert!(!line.set_length(10.0));
    }
}
