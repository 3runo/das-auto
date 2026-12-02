//! Boot-path restore: pins the offline-first contract the splash screen relies
//! on (T1-3). The 0.8-alpha runtime drops a spawned task before its first
//! await, so the persisted-session restore must be synchronous — this test
//! calls `restore_session_sync` directly and asserts it resolves the stored
//! session with no network, and returns `None` when nothing is stored.

use std::sync::Arc;

use dasauto_core::api::AuthService;
use dasauto_core::session::{now_epoch_secs, Session};
use dasauto_core::store::{LocalStore, MemoryStore};
use dasauto_net::SupabaseClient;

fn fresh_session() -> Session {
    Session {
        access_token: "at".into(),
        refresh_token: "rt".into(),
        expires_at: 9_999_999_999,
        user_id: "4f75d5ef-0d6e-4dd7-944f-a76b7843af92".into(),
        email: "bruno.adex@gmail.com".into(),
        admin_access_token: None,
    }
}

fn seeded_client() -> SupabaseClient {
    let store: Arc<dyn LocalStore> = Arc::new(MemoryStore::default());
    let s = fresh_session();
    let _ = store.set_raw(
        dasauto_net::client::SESSION_KEY,
        &serde_json::to_string(&s).unwrap(),
    );
    SupabaseClient::new(Some("https://x".into()), Some("key".into()), store)
}

#[test]
fn boot_restore_sync_returns_stored_session_without_network() {
    let client = seeded_client();
    let s = fresh_session();

    // Synchronous restore must return the persisted session unchanged.
    let restored = client.restore_session_sync();
    assert!(
        restored.is_some(),
        "restore must return the persisted session"
    );
    assert_eq!(restored.unwrap(), s);
}

#[test]
fn boot_restore_sync_none_when_no_session() {
    let store: Arc<dyn LocalStore> = Arc::new(MemoryStore::default());
    let client = SupabaseClient::new(Some("https://x".into()), Some("key".into()), store);

    // No stored session => go straight to NoAuth.
    let restored = client.restore_session_sync();
    assert!(restored.is_none(), "no session must yield None");
}

#[test]
fn boot_restore_sync_does_not_refresh_fresh_token() {
    // The boot path must never touch the network. A fresh token is returned
    // unchanged; the sync method cannot refresh.
    let client = seeded_client();
    let s = fresh_session();

    let restored = client.restore_session_sync();
    let restored = restored.unwrap();
    assert_eq!(restored, s);
    // Still fresh => does not need a refresh.
    assert!(!restored.needs_refresh(now_epoch_secs(), 60));
}
