//! Millwright: a factory-building game for people and language models.
pub mod art;
pub mod belts;
pub mod gfx;
pub mod ground;
pub mod hud;
pub mod layout;
pub mod pack;
pub mod player;
pub mod proto;
pub mod scenario;
pub mod session;
pub mod sim;
pub mod ui;
pub mod view;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod world;
