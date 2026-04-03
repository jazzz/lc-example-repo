mod client;
mod conversations;

// Internal use
use conversations::{Convo, ConvoStore, ConvoType, PrivateConvo, PublicConvo};

// External use
pub use client::{Client, ConvoRegistry};
// Auto Export Store Traits
pub use crate::conversations::{stores::*, ChatError};
