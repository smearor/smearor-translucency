//! The wire vocabulary of `io.smearor.Surface1`.
//!
//! Everything here is `std`-only at the default feature set so headless
//! producers (process manager, tests, tooling) can depend on the contract
//! without pulling GUI stacks. Optional integrations are gated per
//! dependency: `glib` adds the `glib::Enum` wiring used by
//! `smearor-translucency`'s `ParamSpec`s, `schemars` and `async-graphql`
//! add schema derivations for model-shaped consumers.

mod animation_easing;
pub mod env;
mod invalid_surface_property;
pub mod property;
mod supported_properties;
mod surface_capabilities;
mod surface_config;
mod surface_property;
mod surface_region;
mod surface_report;
mod unknown_animation_easing;

pub use animation_easing::AnimationEasing;
pub use invalid_surface_property::InvalidSurfaceProperty;
pub use supported_properties::SupportedProperties;
pub use surface_capabilities::SurfaceCapabilities;
pub use surface_config::SurfaceConfig;
pub use surface_property::SurfaceProperty;
pub use surface_region::SurfaceRegion;
pub use surface_report::SurfaceReport;
pub use unknown_animation_easing::UnknownAnimationEasing;
