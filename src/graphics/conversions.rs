use super::gui_elements::ColorScheme;
use super::instance::CircleInstance;
use super::instance::LineInstance;
use super::vertex::Vertex;

use crate::model::circle::Circle;
use crate::model::line::Line;
use crate::model::point::Point2;

// Vertex colors that will be rendered
const SELECTED_COLOR: [f32; 3] = [1.0, 0.0, 0.0];
const LIGHT_COLOR: [f32; 3] = [0.0, 0.0, 0.0];
const DARK_COLOR: [f32; 3] = [1.0, 1.0, 1.0];

// flatten lines vector into a flat vector of vertices
pub(crate) fn lines_to_vertices(lines: &[Line], color_scheme: ColorScheme) -> Vec<Vertex> {
    let mut vertices = Vec::with_capacity(lines.len() * 2);

    for line in lines {
        for point in [line.start, line.end] {
            vertices.push(Vertex {
                position: gpu_position(point),
                color: entity_color(line.selected, color_scheme),
            });
        }
    }

    vertices
}

// flatten lines into a vec of instances
pub(crate) fn lines_to_instances(lines: &[Line], color_scheme: ColorScheme) -> Vec<LineInstance> {
    lines
        .iter()
        .map(|line| LineInstance {
            start: gpu_position(line.start),
            end: gpu_position(line.end),
            color: entity_color(line.selected, color_scheme),
            thickness: line.thickness,
        })
        .collect()
}

// flatten vector of circles into flat vector of vertices
pub(crate) fn circles_to_instances(
    circles: &[Circle],
    color_scheme: ColorScheme,
    // zoom: f32,
) -> Vec<CircleInstance> {
    circles
        .iter()
        .map(|circle| CircleInstance {
            position: gpu_position(circle.center),
            color: entity_color(circle.selected, color_scheme),
            radius: circle.radius as f32,
            thickness: circle.thickness,
        })
        .collect()
}

fn entity_color(selected: bool, color_scheme: ColorScheme) -> [f32; 3] {
    let joined = (selected, color_scheme);
    match joined {
        (true, _) => SELECTED_COLOR,
        (false, ColorScheme::Light) => LIGHT_COLOR,
        (false, ColorScheme::Dark) | (false, ColorScheme::Grey) => DARK_COLOR,
    }
}

fn gpu_position(point: Point2) -> [f32; 3] {
    [point.x as f32, point.y as f32, 0.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_is_red() {
        assert_eq!(entity_color(true, ColorScheme::Dark), SELECTED_COLOR);
        assert_eq!(entity_color(true, ColorScheme::Light), SELECTED_COLOR);
    }

    #[test]
    fn entities_respect_theme() {
        assert_eq!(entity_color(false, ColorScheme::Dark), DARK_COLOR);
        assert_eq!(entity_color(false, ColorScheme::Light), LIGHT_COLOR);
    }

    #[test]
    fn points_convert() {
        let point = Point2::new(10.5, -25.25);
        assert_eq!(gpu_position(point), [10.5, -25.25, 0.0]);
    }

    #[test]
    fn line_has_one_instance() {
        let line = Line::new(Point2::new(10.0, 20.0), Point2::new(30.0, 40.0));
        let instance = lines_to_instances(&[line], ColorScheme::Light);

        assert_eq!(instance.len(), 1);
        assert_eq!(instance[0].start, [10.0, 20.0, 0.0]);
        assert_eq!(instance[0].end, [30.0, 40.0, 0.0]);
        assert_eq!(instance[0].thickness, 1.0);
    }

    #[test]
    fn line_has_two_vertices() {
        let line1 = Line::new(Point2::new(10.0, 20.0), Point2::new(30.0, 40.0));
        let line2 = Line::new(Point2::new(10.0, 20.0), Point2::new(30.0, 40.0));
        let line3 = Line::new(Point2::new(10.0, 20.0), Point2::new(30.0, 40.0));
        let vertices = lines_to_vertices(&[line1, line2, line3], ColorScheme::Light);

        assert_eq!(vertices.len(), 6);
    }

    #[test]
    fn circle_preserves_geometry() {
        let circle = Circle::new(Point2::new(100.0, 200.0), 25.0);
        let instance = circles_to_instances(&[circle], ColorScheme::Dark);

        assert_eq!(instance.len(), 1);
        assert_eq!(instance[0].position, [100.0, 200.0, 0.0]);
        assert_eq!(instance[0].radius, 25.0);
        assert_eq!(instance[0].thickness, 1.0);
    }

    #[test]
    fn empty() {
        let circle_instance = circles_to_instances(&[], ColorScheme::Dark);
        let vertices = lines_to_vertices(&[], ColorScheme::Light);
        let instances = lines_to_instances(&[], ColorScheme::Light);

        assert_eq!(instances, Vec::new());
        assert_eq!(vertices, Vec::new());
        assert_eq!(circle_instance, Vec::new());
    }
}
