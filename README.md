# ConvoTraits

This is an example repo of how Storage traits could work in LogosChat.

**Features**:
- Conversations define their own storage requirements.
- Storage implementations must provide the required functionality.
- Conversations are generic over the storage provider
- Clients are generic over the Storage Providers
- Clients are unaware of ConversationTypes for operation - ( Constructors are required to know about Specific conversationTypes )
- StorageProviders are unaware of the type conversation types.
- Adding new Conversation types requires a single update (ConvoLoader)
- Platform clients (desktop-client) are only implement platform specific behavior

## Layout

**`crate/core`**: Backend Implementation of Chat

**`crate/desktop_client`**: Sample platform client implementation

### Components
**`crate/core/src/client.rs`**: Generic Client implementation

**`crate/core/src/conversations.rs`**: Conversation trait definitions

**`crate/desktop_client/src/main.rs`**: Example Platform client

**`crate/desktop_client/src/store.rs`**: Example KV Storage implementation

## Examples

Run with `cargo run`

output should be:
```
Saro(Private) ----> Hello over private channel
Raya(Private) <---- Some("Hello over private channel")
Raya(Public) ----> Reply over public channel
Saro(Public) <---- Some("Reply over public channel")
Done
```


## Future Work

- Conversations can choose arbitrary storage requirements. This may be burdensome for Storage Implementations.
    - Providing some restrictions could make it easier on implementors (either via traits or protocol spec)
- Error handling, this .unwraps and ignores Results to keep it simple. Any solution would need to handle errors appropriately 
- Creating a GroupConvo trait if Groups have unique api requirements.

