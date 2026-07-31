use crate::state::Action;
use crate::ui::tiles::TilePane;
use egui::{Ui, Vec2, WidgetText};
use egui_tiles::TileId;
use emulator_core::EmulatorHandle;
use emulator_core::devices::framebuffer::FrameBuffer;
use emulator_core::memory::PhysAddr;
use std::any::Any;

pub struct FrameBufferUi {
    device: FrameBuffer,
    texture: Option<egui::TextureHandle>,
}

impl FrameBufferUi {
    pub fn new(width: u32, height: u32, addr: PhysAddr, emulator: EmulatorHandle) -> Self {
        Self {
            device: FrameBuffer::new(width, height, addr, emulator),
            texture: None,
        }
    }
}

impl TilePane for FrameBufferUi {
    fn title(&self) -> WidgetText {
        "Framebuffer".into()
    }
    fn ui(&mut self, ui: &mut Ui, _tile_id: TileId) -> Option<Action> {
        let frame = self.device.read();
        let width = self.device.width();
        let height = self.device.height();

        // get or create the texture
        let texture = self.texture.get_or_insert_with(|| {
            ui.load_texture(
                "framebuffer",
                egui::ColorImage {
                    size: [width, height],
                    source_size: Vec2::from([width as f32, height as f32]),
                    pixels: vec![egui::Color32::BLACK; width * height],
                },
                egui::TextureOptions::NEAREST,
            )
        });

        let pixels: Vec<egui::Color32> = frame
            .as_chunks::<4>().0
            .iter()
            .map(|&[red, green, blue, _alpha]| {
                egui::Color32::from_rgba_premultiplied(red, green, blue, 255)
            })
            .collect();

        texture.set(
            egui::ColorImage {
                size: [width, height],
                source_size: Vec2::from([width as f32, height as f32]),
                pixels,
            },
            egui::TextureOptions::NEAREST,
        );

        // scale to fit available space while preserving aspect ratio
        let available = ui.available_size();
        let aspect = width as f32 / height as f32;
        let size = if available.x / aspect <= available.y {
            egui::vec2(available.x, available.x / aspect)
        } else {
            egui::vec2(available.y * aspect, available.y)
        };

        ui.image(egui::load::SizedTexture::new(texture.id(), size));
        None
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
