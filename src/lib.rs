#![forbid(unsafe_code)]

pub mod atomic;
pub mod channel;
pub mod error;
pub mod mirror;
pub mod notifier;
pub mod support;
pub mod updater;

pub use channel::UpdateChannel;
pub use error::UpdateError;
pub use notifier::UpdateNotifier;
pub use support::{SupportLevel, SupportSchedule, SupportWindow};
pub use updater::{Update, UpdateConfig, UpdateManager, UpdateState, UpdateStatus};
