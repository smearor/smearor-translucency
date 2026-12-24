//! smearor-translucency interactive demo
//!
//! A libadwaita window whose backdrop, descendant backgrounds and input
//! handling are controlled live through the widget's animated setters.
//!
//! ```sh
//! cargo run -p smearor-translucency --example interactive_demo
//! ```

use gtk4::Align;
use gtk4::Box;
use gtk4::DropDown;
use gtk4::FlowBox;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::SelectionMode;
use gtk4::Switch;
use gtk4::ToggleButton;
use gtk4::Widget;
use gtk4::gdk::RGBA;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::HeaderBar;
use libadwaita::ToolbarView;
use libadwaita::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_color::PaletteDefinition;
use smearor_commons_color::SMEAROR;
use smearor_translucency::SmearorTranslucency;
use smearor_translucency_model::AnimationEasing;
use std::str::FromStr;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.translucency.interactive_demo").build();

    application.connect_startup(|_| {
        if let Err(error) = adw::init() {
            eprintln!("warning: failed to initialize libadwaita: {error}");
        }
    });
    application.connect_activate(build_ui);
    application.run()
}

fn build_ui(application: &Application) {
    let window = ApplicationWindow::builder()
        .application(application)
        .title("smearor-translucency - Interactive Demo")
        .default_width(720)
        .default_height(480)
        .build();

    let translucency = SmearorTranslucency::new()
        .with_animations_enabled(true)
        .with_animation_speed(600)
        .with_animation_easing(AnimationEasing::EaseInOut);

    let child_label = Label::builder()
        .label("Content stays opaque while the backdrop fades.")
        .halign(Align::Center)
        .valign(Align::Center)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(24)
        .margin_end(24)
        .build();
    translucency.set_child(Some(&child_label.upcast::<Widget>()));

    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&HeaderBar::new());

    let split = Box::new(Orientation::Horizontal, 0);
    split.append(&controls(&translucency));
    split.append(&translucency);
    translucency.set_hexpand(true);
    toolbar_view.set_content(Some(&split));

    window.set_content(Some(&toolbar_view));
    window.present();
}

/// The control column driving the widget's animated setters.
fn controls(translucency: &SmearorTranslucency) -> Widget {
    let column = Box::new(Orientation::Vertical, 12);
    column.set_margin_top(18);
    column.set_margin_bottom(18);
    column.set_margin_start(18);
    column.set_margin_end(18);
    column.set_size_request(280, -1);

    for (title, setter) in [
        (
            "Background opacity",
            SmearorTranslucency::set_background_opacity_with_animation as fn(&SmearorTranslucency, f64),
        ),
        ("Child background opacity", SmearorTranslucency::set_child_background_opacity_with_animation),
    ] {
        let label = Label::builder().label(title).halign(Align::Start).build();
        let slider = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.05);
        slider.set_value(1.0);
        let widget = translucency.clone();
        slider.connect_value_changed(move |slider| setter(&widget, slider.value()));
        column.append(&label);
        column.append(&slider);
    }

    // Backdrop tint picker: grouped toggles act like radio buttons over
    // the Smearor brand palette. "Theme" selects `None` - switching
    // tints lerps color channels, toggling to/from "Theme" crossfades
    // against the theme backdrop.
    let tint_label = Label::builder().label("Background color").halign(Align::Start).build();
    column.append(&tint_label);
    let swatches = FlowBox::new();
    swatches.set_row_spacing(6);
    swatches.set_column_spacing(6);
    swatches.set_max_children_per_line(3);
    swatches.set_selection_mode(SelectionMode::None);
    let tints: Vec<(String, Option<RGBA>)> = std::iter::once(("Theme".to_string(), None))
        .chain(SMEAROR.iter().map(|(slot, color)| {
            let tint = RGBA::from(Color::<f64>::from(*color));
            (brand_label(slot.name()), Some(RGBA::new(tint.red(), tint.green(), tint.blue(), 0.4)))
        }))
        .collect();
    let mut group_leader: Option<ToggleButton> = None;
    for (name, color) in tints {
        let button = ToggleButton::with_label(&name);
        match &group_leader {
            Some(leader) => button.set_group(Some(leader)),
            None => {
                button.set_active(true);
                group_leader = Some(button.clone());
            }
        }
        let widget = translucency.clone();
        button.connect_toggled(move |button| {
            if button.is_active() {
                widget.set_background_color_with_animation(color);
            }
        });
        swatches.insert(&button, -1);
    }
    column.append(&swatches);

    {
        let (title, initial, setter) = (
            "Child background color (purple)",
            RGBA::new(0.4, 0.2, 0.6, 1.0),
            SmearorTranslucency::set_child_background_color_with_animation as fn(&SmearorTranslucency, Option<RGBA>),
        );
        let row = Box::new(Orientation::Horizontal, 8);
        let label = Label::builder().label(title).halign(Align::Start).hexpand(true).build();
        let toggle = Switch::new();
        toggle.set_valign(Align::Center);
        let widget = translucency.clone();
        toggle.connect_active_notify(move |toggle| setter(&widget, toggle.is_active().then_some(initial)));
        row.append(&label);
        row.append(&toggle);
        column.append(&row);
    }

    let row = Box::new(Orientation::Horizontal, 8);
    let label = Label::builder().label("Click through").halign(Align::Start).hexpand(true).build();
    let toggle = Switch::new();
    toggle.set_valign(Align::Center);
    let widget = translucency.clone();
    toggle.connect_active_notify(move |toggle| widget.set_click_through(toggle.is_active()));
    row.append(&label);
    row.append(&toggle);
    column.append(&row);

    let label = Label::builder().label("Animation speed (ms)").halign(Align::Start).margin_top(12).build();
    let slider = Scale::with_range(Orientation::Horizontal, 0.0, 2000.0, 50.0);
    slider.set_value(600.0);
    let widget = translucency.clone();
    slider.connect_value_changed(move |slider| widget.set_animation_speed_ms(slider.value() as u64));
    column.append(&label);
    column.append(&slider);

    let row = Box::new(Orientation::Horizontal, 8);
    let label = Label::builder().label("Easing").halign(Align::Start).hexpand(true).build();
    let names: Vec<String> = AnimationEasing::ALL.iter().map(ToString::to_string).collect();
    let easing = DropDown::from_strings(&names.iter().map(String::as_str).collect::<Vec<_>>());
    easing.set_selected(1); // ease-in-out
    let widget = translucency.clone();
    easing.connect_selected_notify(move |dropdown| {
        if let Some(name) = names.get(dropdown.selected() as usize)
            && let Ok(easing) = AnimationEasing::from_str(name)
        {
            widget.set_animation_easing(easing);
        }
    });
    row.append(&label);
    row.append(&easing);
    column.append(&row);

    column.upcast()
}

/// `"selective-yellow"` -> `"Selective Yellow"` for the toggle labels.
fn brand_label(name: &str) -> String {
    name.split('-')
        .map(|word| match word.chars().next() {
            Some(first) => first.to_uppercase().chain(word.chars().skip(1)).collect(),
            None => String::new(),
        })
        .collect::<Vec<String>>()
        .join(" ")
}
