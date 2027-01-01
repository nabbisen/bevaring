//! What a test arranges in the store in memory is what the store answers.
//!
//! The changes of a session are held against the database in the adapter,
//! by the equivalence of the two stores.

use bevaring_core::access::Principal;
use bevaring_core::id::{SessionId, UserId};
use bevaring_core::session::TokenDigest;
use bevaring_core::time::Timestamp;
use bevaring_core::uuid::Uuid;

use super::{MemoryStore, block_on};
use crate::ports::Directory;

const NOW: i64 = 1_000_000;

fn digest(digit: char) -> TokenDigest {
    String::from(digit)
        .repeat(TokenDigest::LENGTH)
        .parse()
        .unwrap()
}

#[test]
fn a_session_that_was_arranged_names_its_user_while_it_lives() {
    let user = UserId::from_uuid(Uuid::from_u128(1));
    let mut store = MemoryStore::new();
    store.add_principal(Principal::from_directory(
        user,
        "Person".to_owned(),
        Vec::new(),
    ));
    for (number, digit, expires_at) in [(1, 'a', NOW + 1), (2, 'b', NOW), (3, 'c', NOW + 1)] {
        store.add_session(
            SessionId::from_uuid(Uuid::from_u128(number)),
            digest(digit),
            user,
            Timestamp::from_unix_millis(expires_at),
        );
    }
    store.end_session_of(&digest('c'));

    let found = |store: &MemoryStore, digit| {
        block_on(store.session_user(&digest(digit), Timestamp::from_unix_millis(NOW))).unwrap()
    };
    // One that lives, one at the end of its lifetime, one that has ended,
    // and one that was never arranged.
    assert_eq!(found(&store, 'a'), Some(user));
    assert_eq!(found(&store, 'b'), None);
    assert_eq!(found(&store, 'c'), None);
    assert_eq!(found(&store, 'd'), None);

    // A user who is no longer active is named by no session.
    store.remove_principal(user);
    assert_eq!(found(&store, 'a'), None);
}
