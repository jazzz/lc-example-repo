/// An Example Conversation which uses Per-object approach to  defining storage requirements.
/// In this model the Conversation creates a Storage trait which serves its entire storage needs { Create, Read, Update, Delete }
/// This gives the conversation fine control over state management if desired.
///
use super::{ChatError, Convo, ConvoType};
use rand::random;
use std::{cell::RefCell, collections::HashMap, fmt, rc::Rc};

pub trait PrivateConvoStore {
    fn save_key(&mut self, convo_id: &str, key_id: &str, val: u16) -> Result<(), ChatError>;
    fn load_key(&self, convo_id: &str, key_id: &str) -> Result<u16, ChatError>;
    fn list_keys(&self, convo_id: &str) -> Vec<String>;
}

pub struct PrivateConvo<S: PrivateConvoStore + 'static> {
    id: String,
    keys: HashMap<String, u16>,
    store: Rc<RefCell<S>>,
}

impl<S: PrivateConvoStore + 'static> fmt::Debug for PrivateConvo<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrivateConvo")
            .field("id", &self.id)
            .finish()
    }
}

impl<S: PrivateConvoStore + 'static> PrivateConvo<S> {
    // Create a new Conversation instance.
    pub fn new(id: String, store: Rc<RefCell<S>>) -> Self {
        PrivateConvo {
            id,
            keys: HashMap::new(),
            store,
        }
    }

    // Hydrate existing conversation from storage
    pub fn load_from(id: &str, store: Rc<RefCell<S>>) -> Result<Self, ChatError> {
        let mut keys = HashMap::new();
        {
            let s = store.borrow();
            for k in s.list_keys(id) {
                keys.insert(k.clone(), s.load_key(id, &k)?);
            }
        }
        Ok(PrivateConvo {
            id: id.to_string(),
            keys,
            store,
        })
    }

    pub fn add_encryption_key(&mut self, key_ref: &str, key: u16) {
        self.keys.insert(key_ref.to_string(), key);
        self.store
            .borrow_mut()
            .save_key(self.id(), key_ref, key)
            .unwrap();
    }
}

impl<S: PrivateConvoStore + 'static> ConvoType for PrivateConvo<S> {
    const TYPE_TAG: &'static str = "private";
}

impl<S: PrivateConvoStore + 'static> Convo for PrivateConvo<S> {
    fn id(&self) -> &str {
        &self.id
    }

    fn send_message(&mut self, content: &str) -> Result<Vec<u8>, ChatError> {
        self.add_encryption_key(&content, random::<u16>());
        let encoded = content
            .chars()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join("^");
        Ok(encoded.into_bytes())
    }

    fn handle_frame(&mut self, payload: Vec<u8>) -> Result<Option<String>, ChatError> {
        let encoded = String::from_utf8(payload).map_err(|e| e.to_string())?;
        let decoded: String = encoded.split('^').collect();
        Ok(Some(decoded))
    }
}
