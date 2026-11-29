pub mod clipboard;
pub mod data_location;
pub mod images;
pub mod store;

#[cfg(feature = "desktop")]
mod desktop;

#[cfg(feature = "desktop")]
mod updates;

#[cfg(feature = "desktop")]
pub use desktop::run;
