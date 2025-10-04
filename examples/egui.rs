//! egui example - you will most certainly want to paste the EguiVisitor impl

use configurable::support::{ConfigurableData, Data, FromDefault, Range};
use configurable::*;
use eframe::NativeOptions;
use egui::emath;

fn main() -> eframe::Result {
    eframe::run_native(
        "Configurable",
        NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}

#[derive(NamedChoice, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AuraRequires {
    Weapon,
    Click,
}

#[derive(Configurable, Debug)]
struct AuraConfig {
    #[range(0.0f32..8.0f32)]
    #[default = 3.0]
    pub range: f32,
    #[range(0u16..500u16)]
    #[default = 15]
    pub packets: u16,
    #[tree]
    #[default(MultiEnum::default(&[AuraRequires::Click]))]
    pub requires: MultiEnum<AuraRequires>,
}

#[derive(NamedChoice, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SpammerConverter {
    None,
    Leet
}

#[derive(Configurable, Debug)]
struct SpammerConfig {
    #[default("default".into())]
    pub key: String,
    #[tree]
    #[default(StringArray::default(&["default"]))]
    pub keys: StringArray,
    #[tree]
    #[default(SpammerConverter::None)]
    pub converter: EnumChoice<SpammerConverter>,
}

struct App {
    aura: AuraConfig,
    spammer: SpammerConfig,
}

impl Default for App {
    fn default() -> Self {
        Self {
            aura: AuraConfig::from_default(()),
            spammer: SpammerConfig::from_default(()),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        egui::Window::new("Aura").show(ctx, |ui| {
            let mut visitor = EguiVisitor { ui };
            self.aura
                .accept_values(&ConfigurableData::construct("Aura", (), ()), &mut visitor);
        });
        egui::Window::new("Spammer").show(ctx, |ui| {
            let mut visitor = EguiVisitor { ui };
            self.spammer.accept_values(
                &ConfigurableData::construct("Spammer", (), ()),
                &mut visitor,
            );
        });
    }
}

struct EguiVisitor<'ui> {
    ui: &'ui mut egui::Ui,
}

impl<'ui> EguiVisitor<'ui> {
    fn visit_number<Num: emath::Numeric>(
        &mut self,
        name: &'static str,
        default: Num,
        range: Range<Num>,
        value: &mut Num,
    ) {
        self.ui
            .add(egui::Slider::new(value, range.start..=range.end).text(name));
    }
}

impl<'ui> Visitor for EguiVisitor<'ui> {
    fn visit_configurable<'a, C: Configurable<Data = ConfigurableData>>(
        &'a mut self,
        name: &'static str,
        value: &'a mut C,
    ) {
        self.ui.collapsing(name, |ui| {
            ui.vertical(|ui| {
                let mut nested_visitor = EguiVisitor { ui };
                value.accept_values(&C::Data::construct(name, (), ()), &mut nested_visitor);
            });
        });
    }

    fn visit_f64(&mut self, name: &'static str, default: f64, range: Range<f64>, value: &mut f64) {
        self.visit_number(name, default, range, value);
    }
    fn visit_f32(&mut self, name: &'static str, default: f32, range: Range<f32>, value: &mut f32) {
        self.visit_number(name, default, range, value);
    }
    fn visit_u8(&mut self, name: &'static str, default: u8, range: Range<u8>, value: &mut u8) {
        self.visit_number(name, default, range, value);
    }
    fn visit_u16(&mut self, name: &'static str, default: u16, range: Range<u16>, value: &mut u16) {
        self.visit_number(name, default, range, value);
    }
    fn visit_i8(&mut self, name: &'static str, default: i8, range: Range<i8>, value: &mut i8) {
        self.visit_number(name, default, range, value);
    }
    fn visit_i16(&mut self, name: &'static str, default: i16, range: Range<i16>, value: &mut i16) {
        self.visit_number(name, default, range, value);
    }
    fn visit_usize(
        &mut self,
        name: &'static str,
        default: usize,
        range: Range<usize>,
        value: &mut usize,
    ) {
        self.visit_number(name, default, range, value);
    }
    fn visit_isize(
        &mut self,
        name: &'static str,
        default: isize,
        range: Range<isize>,
        value: &mut isize,
    ) {
        self.visit_number(name, default, range, value);
    }
    fn visit_u32(&mut self, name: &'static str, default: u32, range: Range<u32>, value: &mut u32) {
        self.visit_number(name, default, range, value);
    }
    fn visit_u64(&mut self, name: &'static str, default: u64, range: Range<u64>, value: &mut u64) {
        self.visit_number(name, default, range, value);
    }
    fn visit_i32(&mut self, name: &'static str, default: i32, range: Range<i32>, value: &mut i32) {
        self.visit_number(name, default, range, value);
    }
    fn visit_i64(&mut self, name: &'static str, default: i64, range: Range<i64>, value: &mut i64) {
        self.visit_number(name, default, range, value);
    }
    fn visit_string(&mut self, name: &'static str, default: &'static str, value: &mut String) {
        self.ui.vertical(|ui| {
            ui.label(name);
            ui.text_edit_singleline(value);
        });
    }

    fn visit_string_array(
        &mut self,
        name: &'static str,
        default: &'static [&'static str],
        value: &mut Vec<String>,
    ) {
        self.ui.collapsing(name, |ui| {
            ui.vertical(|ui| {
                if ui
                    .vertical_centered_justified(|ui| ui.button("Add").clicked())
                    .inner
                {
                    value.push(String::new());
                }

                let mut delete = None;

                for (i, v) in value.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(v);
                        if ui.button("x").clicked() {
                            delete = Some(i);
                        }
                    });
                }

                if let Some(i) = delete {
                    value.remove(i);
                }
            });
        });
    }

    fn visit_bool(&mut self, name: &'static str, default: bool, value: &mut bool) {
        self.ui.checkbox(value, name);
    }

    fn visit_multi_enum<'a, E: NamedChoice>(
        &mut self,
        name: &'static str,
        default: &'static [E],
        value: &mut std::collections::HashSet<E>,
    ) {
        self.ui.collapsing(name, |ui| {
            ui.horizontal_wrapped(|ui| {
                for choice in E::values() {
                    let contains = value.contains(choice);
                    if ui
                        .add(egui::Button::selectable(contains, choice.name()))
                        .clicked()
                    {
                        if contains {
                            value.remove(choice);
                        } else {
                            value.insert(*choice);
                        }
                    }
                }
            });
        });
    }

    fn visit_enum<'a, E: NamedChoice>(
        &mut self,
        name: &'static str,
        default: E,
        value: &mut E,
    ) {
        egui::ComboBox::new(name, name)
            .selected_text(value.name())
            .show_ui(self.ui, |ui| {
                for choice in E::values() {
                    ui.selectable_value(value, *choice, choice.name());
                }
            });
    }
}
