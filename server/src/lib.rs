//! The server of Sunibgram.
//!
//! `features` has a folder for each feature and in it a folder for each use case, with its route, rules and
//! SQL together. The files next to them are what the use cases of that feature share. `platform` knows no
//! feature. `app` connects everything.

pub mod app;
pub mod features;
pub mod platform;
