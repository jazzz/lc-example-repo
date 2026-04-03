// This File shows a example Storage Implementation
// It uses InMemory HashMaps for simplicity, but could easily be extended to use Sql or any other mechanism
//

use std::collections::HashMap;

use core::{ChatError, ConvoRegistry, PrivateConvoStore, PublicConvoStore};

enum StorageValue {
    U16(u16),
}

#[derive(Hash, Eq, PartialEq)]
struct Key(String);

impl From<Vec<&str>> for Key {
    fn from(value: Vec<&str>) -> Self {
        Key(value.join("/"))
    }
}

// This Example implements both a KeyValue store and a binary blob storage backend.
// This is soley to show how they would look. In SQL this could be implemented by creating table and mapping the data.
pub struct InMemStore {
    serialized_data: HashMap<String, Vec<u8>>,
    convos: HashMap<String, &'static str>,
    kv_store: HashMap<Key, StorageValue>,
}

impl InMemStore {
    pub fn new() -> Self {
        InMemStore {
            serialized_data: HashMap::new(),
            convos: HashMap::new(),
            kv_store: HashMap::new(),
        }
    }
}

impl ConvoRegistry for InMemStore {
    fn register(&mut self, id: &str, type_tag: &'static str) {
        self.convos.insert(id.into(), type_tag);
    }

    fn list_conversations(&self) -> Vec<&str> {
        self.convos.keys().map(|s| s.as_str()).collect()
    }

    fn type_of(&self, id: &str) -> Option<&'static str> {
        self.convos.get(id).map(|x| *x)
    }
}
impl PrivateConvoStore for InMemStore {
    fn save_key(&mut self, convo_id: &str, key_id: &str, val: u16) -> Result<(), ChatError> {
        self.kv_store.insert(
            vec!["store:key", convo_id, key_id].into(),
            StorageValue::U16(val),
        );
        Ok(())
    }

    fn load_key(&self, convo_id: &str, key_id: &str) -> Result<u16, ChatError> {
        match self
            .kv_store
            .get(&vec!["store:key", convo_id, key_id].into())
        {
            Some(StorageValue::U16(v)) => Ok(*v),
            _ => Err(format!("key not found: {key_id} for convo {convo_id}")),
        }
    }

    fn list_keys(&self, convo_id: &str) -> Vec<String> {
        let prefix = format!("store:key/{convo_id}/");
        self.kv_store
            .keys()
            .filter(|k| k.0.starts_with(&prefix))
            .map(|k| k.0[prefix.len()..].to_string())
            .collect()
    }
}

impl PublicConvoStore for InMemStore {
    fn create_public(&mut self, id: &str, data: &[u8]) -> Result<(), ChatError> {
        self.serialized_data
            .insert(format!("public/{id}"), data.to_vec());
        Ok(())
    }

    fn load_public(&self, id: &str) -> Result<Vec<u8>, ChatError> {
        self.serialized_data
            .get(&format!("public/{id}"))
            .cloned()
            .ok_or_else(|| format!("public convo not found: {id}"))
    }

    fn update_public(&mut self, id: &str, data: &[u8]) -> Result<(), ChatError> {
        let val = self
            .serialized_data
            .get_mut(&format!("public/{id}"))
            .ok_or(String::from("not found"))?;
        *val = data.to_vec();

        Ok(())
    }
}
