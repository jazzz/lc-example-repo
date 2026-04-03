/// An Example Conversation which uses a batch serialization approach.
/// In this model the Conversation creates a Storage trait which serves its entire storage needs { Create, Read, Update, Delete }
/// This gives the conversation fine control over state management if desired.
///
use super::{ChatError, Convo, ConvoType};
use std::{cell::RefCell, fmt, rc::Rc};

pub trait PublicConvoStore {
    fn create_public(&mut self, id: &str, data: &[u8]) -> Result<(), ChatError>;
    fn load_public(&self, id: &str) -> Result<Vec<u8>, ChatError>;
    fn update_public(&mut self, id: &str, data: &[u8]) -> Result<(), ChatError>;
}

pub struct PublicConvo<S: PublicConvoStore + 'static> {
    id: String,
    store: Rc<RefCell<S>>,
    msg_count_in: u32,
    msg_count_out: u32,
}

impl<S: PublicConvoStore + 'static> fmt::Debug for PublicConvo<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PublicConvo").field("id", &self.id).finish()
    }
}

impl<S: PublicConvoStore + 'static> PublicConvo<S> {
    pub fn new(id: String, store: Rc<RefCell<S>>) -> Self {
        let obj = PublicConvo {
            id: id.clone(),
            store: store.clone(),
            msg_count_in: 0,
            msg_count_out: 0,
        };

        store
            .borrow_mut()
            .create_public(&id, &obj.serialize())
            .unwrap();

        obj
    }

    pub fn deserialize(id: &str, store: Rc<RefCell<S>>) -> Result<Self, ChatError> {
        let serialized_data = store.borrow().load_public(id)?;
        let s = String::from_utf8_lossy(serialized_data.as_slice());
        let parts: Vec<&str> = s.split('/').collect();

        Ok(PublicConvo {
            id: id.to_string(),
            store,
            msg_count_in: parts[1].parse().unwrap(),
            msg_count_out: parts[2].parse().unwrap(),
        })
    }

    fn serialize(&self) -> Vec<u8> {
        let s = format!("{}/{}/{}", self.id, self.msg_count_in, self.msg_count_out);
        s.into_bytes()
    }

    fn update(&self) -> Result<(), ChatError> {
        self.store
            .borrow_mut()
            .update_public(self.id(), self.serialize().as_slice())
    }

    // State Modifier Functions
    fn inc_msg_in(&mut self) -> Result<(), ChatError> {
        self.msg_count_in += 1;
        self.update()
    }

    fn inc_msg_out(&mut self) -> Result<(), ChatError> {
        self.msg_count_out += 1;
        self.update()
    }
}

impl<S: PublicConvoStore + 'static> ConvoType for PublicConvo<S> {
    const TYPE_TAG: &'static str = "public";
}

impl<S: PublicConvoStore + 'static> Convo for PublicConvo<S> {
    fn id(&self) -> &str {
        &self.id
    }

    fn send_message(&mut self, content: &str) -> Result<Vec<u8>, ChatError> {
        let encoded = content
            .chars()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join("_");

        // Modify State
        self.inc_msg_out()?;
        Ok(encoded.into_bytes())
    }

    fn handle_frame(&mut self, payload: Vec<u8>) -> Result<Option<String>, ChatError> {
        let encoded = String::from_utf8(payload).map_err(|e| e.to_string())?;
        let decoded: String = encoded.split('_').collect();

        // Modify State
        self.inc_msg_in()?;
        Ok(Some(decoded))
    }
}
