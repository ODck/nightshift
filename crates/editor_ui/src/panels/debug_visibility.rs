//! Debug visibility panel for UI testing and validation.

use engine_core::app::Core;

use crate::{EditorPanel, EditorState};

#[derive(Debug, Clone, PartialEq)]
pub struct DebugVisibilityPanel {
    title: String,
}

impl DebugVisibilityPanel {
    pub fn new() -> Self {
        Self {
            title: "Debug Visibility".to_string(),
        }
    }
}

impl Default for DebugVisibilityPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorPanel for DebugVisibilityPanel {
    fn name(&self) -> &str {
        &self.title
    }

    fn draw(&mut self, ui: &mut egui::Ui, _app: &mut Core, editor_state: &mut EditorState) {
        ui.colored_label(
            egui::Color32::from_rgb(255, 100, 100),
            "🔴 If you see this RED text, UI is working! 🔴"
        );
        
        if ui.button(egui::RichText::new("BRIGHT YELLOW TEST BUTTON")
            .color(egui::Color32::BLACK)
            .background_color(egui::Color32::YELLOW)
            .size(16.0)).clicked() {
            println!("🎉 SUCCESS: UI button clicked - interface is visible and interactive!");
        }
        
        ui.separator();
        ui.label(format!("Command queue length: {}", editor_state.command_queue().len()));
    }
}