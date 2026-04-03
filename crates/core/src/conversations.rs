pub(crate) mod private;
pub(crate) mod public;
// ADD_CONVO(!) //

use std::fmt::Debug;

pub type ChatError = String;

/// Dyn-compatible trait for runtime polymorphism via `Box<dyn Convo>`.
pub trait Convo: Debug {
    fn id(&self) -> &str;
    fn send_message(&mut self, content: &str) -> Result<Vec<u8>, ChatError>;
    fn handle_frame(&mut self, payload: Vec<u8>) -> Result<Option<String>, ChatError>;
}

/// Separate trait for the static type tag — not dyn-compatible, used only at compile time.
/// Requires `Convo`, so `convo.id()` is accessible wherever `C: ConvoType`.
pub trait ConvoType: Convo {
    const TYPE_TAG: &'static str;
}

pub use private::PrivateConvo;
pub use public::PublicConvo;
// ADD_CONVO(!) //

/// All Conversation Store traits in one place. Add a new line here when adding a new conversation type.
/// `lib.rs` re-exports this module wholesale and never needs to change.
pub mod stores {
    pub use super::private::PrivateConvoStore;
    pub use super::public::PublicConvoStore;
}

/// Aggregate store supertrait. Adding a new conversation type = one new line here.
pub trait ConvoStore: stores::PrivateConvoStore + stores::PublicConvoStore {}
impl<T: stores::PrivateConvoStore + stores::PublicConvoStore> ConvoStore for T {}
