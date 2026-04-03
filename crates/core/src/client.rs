use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::{ChatError, Convo, ConvoStore, ConvoType, PrivateConvo, PublicConvo};

// This Trait describes the functionality for managing which Conversations exist and what type they are.
// This Allows clients to enumate all available Conversations, as well as look up what Conversation is responsible
// for hydrating them.
pub trait ConvoRegistry {
    fn register(&mut self, id: &str, type_tag: &'static str);
    fn type_of(&self, id: &str) -> Option<&'static str>;
    fn list_conversations(&self) -> Vec<&str>;
}

// Define a SuperTrait for export. This Combines the Clients storage requirements with the
// Converations Storage requirements. These don't need to be combined however they make it easy to
// Pass in a single Storage provider.
pub trait StorageProvider: ConvoRegistry + ConvoStore {}
impl<T: ConvoRegistry + ConvoStore> StorageProvider for T {}

/// This object is responsible for linking the stored TAG_TYPE with the Concrete Convo Impl
/// This is the only place that needs to know how to create a specific Conversation type.
/// Could be moved into Conversations module.
pub struct ConvoLoader;

impl ConvoLoader {
    fn load<S: StorageProvider + 'static>(store: Rc<RefCell<S>>, id: &str) -> Box<dyn Convo> {
        let type_tag = store.borrow().type_of(id);
        match type_tag {
            Some(PrivateConvo::<S>::TYPE_TAG) => {
                Box::new(PrivateConvo::load_from(id, Rc::clone(&store)).unwrap())
            }
            Some(PublicConvo::<S>::TYPE_TAG) => {
                Box::new(PublicConvo::deserialize(id, Rc::clone(&store)).unwrap())
            }
            _ => panic!("unknown convo id: {id}"),
        }
    }
}

// This is an example client Which:
// - is agnostic over the Storage Implementation
// - doesn't need to be updated to add new ConversationTypes, Changes to the ConversationConstructors would constitue a change
// - Implements a Simple InMemory Cache.
pub struct Client<S: StorageProvider + 'static> {
    store: Rc<RefCell<S>>,
    cache: HashMap<String, Box<dyn Convo>>,
}

impl<S: StorageProvider + 'static> Client<S> {
    pub fn new(store: S) -> Self {
        Self {
            store: Rc::new(RefCell::new(store)),
            cache: HashMap::new(),
        }
    }

    fn register<C: ConvoType + 'static>(&mut self, convo: C) {
        self.store.borrow_mut().register(convo.id(), C::TYPE_TAG);
        self.cache.insert(
            convo.id().into(),
            Box::new(convo) as Box<dyn Convo + 'static>,
        );
    }

    pub fn get_convo(&mut self, id: &str) -> &mut dyn Convo {
        if !self.cache.contains_key(id) {
            let convo = ConvoLoader::load(Rc::clone(&self.store), id);
            self.cache.insert(id.to_string(), convo);
        }
        self.cache.get_mut(id).unwrap().as_mut()
    }

    pub fn recv(&mut self, convo_id: &str, bytes: Vec<u8>) -> Result<Option<String>, ChatError> {
        self.get_convo(convo_id).handle_frame(bytes)
    }

    // Conversation Constructors
    pub fn create_private(&mut self, id: &str) -> &mut dyn Convo {
        let convo = PrivateConvo::new(id.to_string(), Rc::clone(&self.store));
        self.register(convo);
        self.get_convo(id)
    }

    pub fn create_public(&mut self, id: &str) -> &mut dyn Convo {
        let convo = PublicConvo::new(id.to_string(), Rc::clone(&self.store));
        self.register(convo);
        self.get_convo(id)
    }
}
