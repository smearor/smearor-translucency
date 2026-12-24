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
mod unknown_animation_easing;

pub use animation_easing::AnimationEasing;
pub use unknown_animation_easing::UnknownAnimationEasing;
