//! smearor-translucency-dbus: D-Bus integration for `SmearorTranslucency`
//!
//! Serves the `io.smearor.Surface1` interface at `/io/smearor/Surface` on
//! the host application's own D-Bus connection so external tools - the
//! smearor process manager in particular - can control the window's
//! translucency at runtime the same way MPRIS controls media players.
//!
//! ```no_run
//! # use gtk4::gio::prelude::ApplicationExt;
//! # use gtk4::prelude::*;
//! # use smearor_translucency_dbus::EnvironmentOverrides;
//! # use smearor_translucency_dbus::SurfaceService;
//! # use smearor_translucency::SmearorTranslucency;
//! # fn activate(window: &gtk4::ApplicationWindow, content: &gtk4::Widget) {
//! let widget = SmearorTranslucency::new();
//! widget.set_child(Some(content));
//! EnvironmentOverrides::from_env().apply(&widget);
//! window.set_child(Some(&widget));
//! if let Some(application) = window.application() {
//!     // Dropping the service unregisters the object again.
//!     let _service = SurfaceService::register_for_application(&application, &widget);
//! }
//! # }
//! ```

mod environment;
mod forward_state;
mod forwarding;
mod method;
mod names;
mod property;
mod service;
mod unknown_method;
mod unknown_property;

pub use environment::EnvironmentOverrides;
pub use names::ENV_PREFIX;
pub use names::INTERFACE_NAME;
pub use names::OBJECT_PATH;
pub use service::SurfaceService;
