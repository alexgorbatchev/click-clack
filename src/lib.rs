//! Click Clack. A tactile, offline toy shelf for phones and foldables.
mod damage;
mod meshes;
pub mod renderer;
mod scene;

#[cfg(test)]
mod acceptance;
#[cfg(target_os = "android")]
mod android;
#[cfg(all(target_os = "android", feature = "glossary"))]
#[path = "../glossary/driver.rs"]
mod camera;
mod door;
pub mod game;
mod latches;
mod lift;
mod marbles;
mod mechanisms;
mod physics;
mod pinball;
mod railway;
mod rocket;
mod shelf;
mod space;
#[cfg(any(target_os = "android", test))]
mod updates;
mod wall;
mod wheel;
mod yard;
