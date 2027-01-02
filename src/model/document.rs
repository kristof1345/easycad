use super::circle::Circle;
use super::line::Line;

#[derive(Debug, Default)]
pub struct Document {
    pub lines: Vec<Line>,
    pub circles: Vec<Circle>,
}

impl Document {
    pub fn add_line(&mut self, line: Line) -> usize {
        let index = self.lines.len();
        self.lines.push(line);
        return index;
    }

    pub fn add_circle(&mut self, circle: Circle) -> usize {
        let index = self.circles.len();
        self.circles.push(circle);
        return index;
    }
}

#[cfg(test)]
mod tests {
    use crate::model::Point2;

    use super::*;

    #[test]
    fn new_document_is_empty() {
        let document = Document::default();

        assert!(document.lines.is_empty());
        assert!(document.circles.is_empty());
    }

    #[test]
    fn adds_line() {
        let mut document = Document::default();
        let line = Line::new(Point2::new(10.0, 20.0), Point2::new(20.0, 30.3));

        let _ = document.add_line(line);

        assert!(document.lines.len() == 1);
    }

    #[test]
    fn adds_circle() {
        let mut document = Document::default();
        let circle = Circle::new(Point2::new(10.0, 20.0), 40.0);

        let _ = document.add_circle(circle);

        assert!(document.circles.len() == 1);
    }

    #[test]
    fn returns_line_index() {
        let mut document = Document::default();
        let line = Line::new(Point2::new(10.0, 20.0), Point2::new(20.0, 30.3));
        let line2 = Line::new(Point2::new(10.0, 20.0), Point2::new(20.0, 30.3));

        assert!(document.add_line(line) == 0);
        assert!(document.add_line(line2) == 1);
    }

    #[test]
    fn returns_circle_index() {
        let mut document = Document::default();
        let circle = Circle::new(Point2::new(10.0, 20.0), 40.0);
        let circle2 = Circle::new(Point2::new(10.0, 20.0), 40.0);

        assert!(document.add_circle(circle) == 0);
        assert!(document.add_circle(circle2) == 1);
    }

    #[test]
    fn preserves_entity_properties() {
        let mut document = Document::default();
        let circle = Circle::new(Point2::new(10.0, 20.0), 40.0);
        let line = Line::new(Point2::new(10.0, 20.0), Point2::new(20.0, 30.3));

        document.add_circle(circle);
        document.add_line(line);

        assert_eq!(document.lines[0].start, Point2::new(10.0, 20.0));
        assert_eq!(document.lines[0].thickness, 1.0);
        assert_eq!(document.lines[0].is_drawing, false);
        assert_eq!(document.lines[0].del, false);
        assert_eq!(document.circles[0].center, Point2::new(10.0, 20.0));
        assert_eq!(document.circles[0].thickness, 1.0);
        assert_eq!(document.circles[0].is_drawing, false);
        assert_eq!(document.circles[0].del, false);
    }
}
