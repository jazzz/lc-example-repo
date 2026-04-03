mod store;

use core::Client;
use std::ops::{Deref, DerefMut};

// This is a platform specific Client Implementation
// Its goal is to provide Specific functionality while being Dry as possible.
// The platform implement could provide extra functionality or provide more generics if needed.
// E.g. It could implement generic SQL queries for StorageProvider and then accept a generic SQLEngine
// allowing users to supply their own.

struct DesktopClient(Client<store::InMemStore>);

impl DesktopClient {
    fn new() -> Self {
        Self(Client::new(store::InMemStore::new()))
    }
}

impl Deref for DesktopClient {
    type Target = Client<store::InMemStore>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for DesktopClient {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

fn main() {
    let cid_private = "sadnjkqwhwe";
    let cid_public = "ajrgklwrl;kj";

    let mut raya = DesktopClient::new();
    raya.create_private(cid_private);
    raya.create_public(cid_public);

    let mut saro = DesktopClient::new();
    saro.create_private(cid_private);
    saro.create_public(cid_public);

    {
        let content = "Hello over private channel";
        let payload = saro
            .get_convo(cid_private)
            .send_message(content)
            .expect("send error private");
        println!("Saro(Private) ----> {}", content);

        let msg = raya
            .get_convo(cid_private)
            .handle_frame(payload)
            .expect("recv error private");
        println!("Raya(Private) <---- {:?}", msg);
    }

    {
        let content = "Reply over public channel";
        let payload = raya
            .get_convo(cid_public)
            .send_message(content)
            .expect("send error public");
        println!("Raya(Public) ----> {}", content);

        let msg = saro
            .get_convo(cid_public)
            .handle_frame(payload)
            .expect("recv error public");
        println!("Saro(Public) <---- {:?}", msg);
    }

    println!("Done");
}
