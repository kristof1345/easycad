use super::circle::Circle;
use super::line::Line;

#[derive(Debug, Default)]
pub struct Document {
    pub lines: Vec<Line>,
    pub circles: Vec<Circle>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_document_is_empty() {
        let document = Document::default();

        assert!(document.lines.is_empty());
        assert!(document.circles.is_empty());
    }
}
