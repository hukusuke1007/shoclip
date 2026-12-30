//! 設定、保存する場所、設定と許可の窓からの頼みごと。OS に触る部分は [`System`] に任せる。

mod files;
mod request;
mod service;
mod system;
pub mod texts;
mod update;

pub use files::{Files, NotPlaced};
pub use request::{Agent, Failure, FolderChoice, Link, Refusal, Request};
pub use service::Service;
pub use system::System;
pub use update::Offer;
