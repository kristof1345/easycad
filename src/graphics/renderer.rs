use crate::graphics::gui_elements::UiAction;
use crate::DrawLineMode;
use crate::DrawingState;
use crate::Mode;
use crate::State;
use egui::WidgetText;
use egui_wgpu::wgpu;
use egui_wgpu::ScreenDescriptor;
use std::iter;

pub fn render(state: &mut State) -> Result<(), wgpu::SurfaceError> {
    let frame = match state.surface.get_current_texture() {
        Ok(frame) => frame,
        Err(wgpu::SurfaceError::Lost) => {
            state.resize(state.size);
            return Ok(());
        }
        Err(wgpu::SurfaceError::Outdated) => {
            return Ok(());
        }
        Err(wgpu::SurfaceError::Timeout) => {
            eprintln!("Surface timeout!");
            return Ok(());
        }
        Err(wgpu::SurfaceError::OutOfMemory) => {
            panic!("Out of memory!");
        }
    };

    let view = frame
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());

    let mut encoder = state
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Command Encoder"),
        });

    {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: state.ui.theme.colors[0] / 255.0,
                        g: state.ui.theme.colors[1] / 255.0,
                        b: state.ui.theme.colors[2] / 255.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        state.update_axis_vertex_buffer();

        // update the draw method to get the right amount of indicies once we get the logic of the indicators down
        render_pass.set_pipeline(&state.xy_axis_render_pipeline);
        render_pass.set_vertex_buffer(0, state.axis_vertex_buffer.slice(..));
        render_pass.set_bind_group(0, &state.camera_bind_group, &[]);
        render_pass.draw(0..state.num_vertices_indicators, 0..1);

        // lines
        render_pass.set_pipeline(&state.render_pipeline);
        render_pass.set_vertex_buffer(0, state.instance_buffer.slice(..));
        render_pass.set_bind_group(0, &state.camera_bind_group, &[]);
        render_pass.draw(0..4, 0..state.document.lines.len() as u32);

        // circles
        render_pass.set_pipeline(&state.render_pipeline2);
        render_pass.set_bind_group(0, &state.camera_bind_group, &[]);
        render_pass.set_vertex_buffer(0, state.instance_buffer_circle.slice(..));
        render_pass.draw(0..4, 0..state.document.circles.len() as u32);
    }

    let screen_descriptor = ScreenDescriptor {
        size_in_pixels: [state.config.width, state.config.height],
        pixels_per_point: state.window().scale_factor() as f32,
    };

    let lines = &mut state.document.lines;
    let circles = &mut state.document.circles;

    let State {
        ui,
        egui,
        device,
        queue,
        window,
        camera,
        ..
    } = state;

    let mut buffers_need_update: bool = false;

    egui.draw(
        device,
        queue,
        &mut encoder,
        window,
        &view,
        screen_descriptor,
        |ui_ctx| ui.gui(ui_ctx, camera, lines, circles, &mut buffers_need_update),
    );

    if let Some(action) = ui.action.take() {
        match action {
            UiAction::DrawLine => {
                state.mode = Mode::DrawLine(DrawLineMode::Normal);
            }
            UiAction::DrawCircle => {
                state.mode = Mode::DrawCircle;
            }
            UiAction::OpenFilePath(path) => {
                let len = path.len();
                let extension: &str = &path[len - 3..len];
                let loaded: Result<(), Box<dyn std::error::Error>> = if extension == "dxf" {
                    state.load_from_dxf(path)
                } else if extension == "cad" {
                    state.load_from_cad(path)
                } else {
                    Err("Unsupported file extension".into())
                };

                match loaded {
                    Ok(_) => println!("loaded file"),
                    Err(error) => eprintln!("i/o error while loading file: {}", error),
                };
            }
            UiAction::SaveFile => {
                let saved = state.save_to_dxf();
                match saved {
                    Ok(_) => println!("file saved"),
                    Err(error) => eprintln!("i/o error while saving file: {}", error),
                };
            }
            UiAction::ChangeTheme => {
                state.update_instance_buffer();
                state.update_circle_instance_buffer();
            }
            UiAction::Input(value) => {
                let desired_value: f64 = value.parse().unwrap_or_else(|_err| {
                    eprintln!("input values isn't a number that can be parsed into f32");
                    0.0
                });

                if desired_value > 0.0 {
                    match state.drawing_state {
                        DrawingState::WaitingForSecondPoint(_start_pos) => {
                            if let Some(i) = state.active_line_index {
                                let last_line = &mut state.document.lines[i as usize];

                                if last_line.set_length(f64::from(desired_value)) {
                                    last_line.is_drawing = false;

                                    state.active_line_index = None;
                                    state.drawing_state = DrawingState::Idle;
                                    state.update_instance_buffer();
                                }
                            }
                        }
                        DrawingState::WaitingForRadius(_start_pos) => {
                            if let Some(i) = state.active_circle_index {
                                let last_circle = &mut state.document.circles[i as usize];

                                if last_circle.set_radius(desired_value) {
                                    last_circle.is_drawing = false;

                                    state.active_circle_index = None;
                                    state.drawing_state = DrawingState::Idle;
                                    state.update_circle_instance_buffer();
                                }
                            }
                        }
                        DrawingState::Idle => {}
                    }
                }
            }
            UiAction::TextEdited(text) => {
                if let Some(text_to_edit) = state.ui.texts.iter_mut().find(|t| t.editing) {
                    text_to_edit.contents = WidgetText::from(text.contents);
                    text_to_edit.annotative = text.annotative;
                    text_to_edit.editing = false;
                }
            }
            UiAction::TextEditCancelled => {
                if let Some(text_to_edit) = state.ui.texts.iter_mut().find(|t| t.editing) {
                    text_to_edit.editing = false;
                }
            }
        }
    }

    if buffers_need_update {
        state.update_instance_buffer();
        state.update_circle_instance_buffer();
    }

    state.queue.submit(iter::once(encoder.finish()));
    frame.present();

    Ok(())
}
