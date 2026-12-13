pub mod clipboard;
pub mod data_location;
pub mod images;
pub mod store;
pub mod vault;

#[cfg(feature = "desktop")]
mod desktop;

#[cfg(all(feature = "desktop", windows))]
mod win_session;

#[cfg(feature = "desktop")]
mod updates;

#[cfg(feature = "desktop")]
pub use desktop::run;
