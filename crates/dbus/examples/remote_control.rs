//! smearor-translucency-dbus remote control demo
//!
//! Minimal libadwaita application serving `io.smearor.Surface1` on its D-Bus
//! connection, so the window's translucency can be controlled externally the
//! same way the smearor process manager does it:
//!
//! ```sh
//! gdbus call --session --dest io.smearor.translucency.dbus_demo \
//!     --object-path /io/smearor/Surface \
//!     --method io.smearor.Surface1.SetBackgroundOpacity 0.5
//!
//! gdbus call --session --dest io.smearor.translucency.dbus_demo \
//!     --object-path /io/smearor/Surface \
//!     --method io.smearor.Surface1.SetBackgroundColor "rgba(40,60,255,0.35)"
//!
//! # Spawn-time configuration injected by the process manager:
//! IO_SMEAROR_SURFACE_BACKGROUND_OPACITY=0.6 IO_SMEAROR_SURFACE_ANIMATIONS=true cargo run -p smearor-translucency-dbus --example remote_control
//! ```

use glib::Propagation;
use gtk4::Justification;
use gtk4::Label;
use gtk4::Widget;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::Application;
use libadwaita::ApplicationWindow;
use libadwaita::HeaderBar;
use libadwaita::ToolbarView;
use libadwaita::prelude::*;
use smearor_translucency::SmearorTranslucency;
use smearor_translucency_dbus::EnvironmentOverrides;
use smearor_translucency_dbus::SurfaceService;
use std::cell::RefCell;

fn main() -> glib::ExitCode {
    let application = Application::builder().application_id("io.smearor.translucency.dbus_demo").build();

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
        .title("smearor-translucency-dbus - Remote Control Demo")
        .default_width(480)
        .default_height(360)
        .build();

    // The process manager may have injected spawn-time configuration
    // through IO_SMEAROR_SURFACE_* variables; absent them, the widget
    // starts at its defaults.
    let translucency = SmearorTranslucency::new();
    EnvironmentOverrides::from_env().apply(&translucency);

    let child_label = Label::builder()
        .label("Fade me via D-Bus:\ngdbus call --session --dest io.smearor.translucency.dbus_demo --object-path /io/smearor/Surface --method io.smearor.Surface1.SetBackgroundOpacity 0.5")
        .justify(Justification::Center)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(24)
        .margin_end(24)
        .build();
    translucency.set_child(Some(&child_label.upcast::<Widget>()));

    // Serve io.smearor.Surface1 at /io/smearor/Surface; the close-request
    // handler drops the service, which unregisters the D-Bus object.
    let service = SurfaceService::register_for_application(application, &translucency);
    if service.is_none() {
        eprintln!("warning: no session bus, running without D-Bus control");
    }
    let service = RefCell::new(service);
    window.connect_close_request(move |_| {
        drop(service.borrow_mut().take());
        Propagation::Proceed
    });

    // Adwaita window layout: header bar on top, demo content below
    let toolbar_view = ToolbarView::new();
    toolbar_view.add_top_bar(&HeaderBar::new());
    toolbar_view.set_content(Some(&translucency));
    window.set_content(Some(&toolbar_view));
    window.present();
}
