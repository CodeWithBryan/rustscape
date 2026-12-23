//! The pinned AccountRegister.read corpus (fixtures/registry, `cargo xtask
//! registry-oracle`), replayed through the handshake decoder and
//! `auth::registry::handle`, the path `runtime.rs` takes. Each case compares
//! the reply byte (or no reply where the original's read throws), the names
//! the availability check looked up and the accounts stored.
use rs09_protocol::{
    login::RsaKey,
    session::{Decoder, Incoming},
};
use rs09_server::auth::{
    Authenticator, Mode, Result,
    account::{Account, UserAccountInfo},
    password::Passwords,
    registry::handle,
    storage::{AccountStorage, InMemoryStorage},
};
use serde_json::Value;
use std::sync::{Arc, Mutex};

const CORPUS: &str = include_str!("../../../fixtures/registry/oracle.jsonl");

/// Documented differences on malformed input (docs/accounts.md): the
/// handshake frames opcode 36 by its outer size byte, so a create whose size
/// promises more bytes than arrived waits for them (no reply) where the
/// original reads the frame from what it has.
const WAITS_FOR_FRAME: &[&str] = &["create_size_only"];

#[derive(Default)]
struct Recording {
    inner: InMemoryStorage,
    checked: Mutex<Vec<String>>,
    stored: Mutex<Vec<(String, String)>>,
}
impl AccountStorage for Recording {
    fn username_taken(&self, username: &str) -> Result<bool> {
        self.checked.lock().unwrap().push(username.to_owned());
        self.inner.username_taken(username)
    }
    fn get_account_info(&self, username: &str, now: i64) -> Result<Account> {
        self.inner.get_account_info(username, now)
    }
    fn store(&self, info: Account) -> Result<()> {
        {
            let fields = info.lock().unwrap();
            self.stored
                .lock()
                .unwrap()
                .push((fields.username.clone(), fields.password.clone()));
        }
        self.inner.store(info)
    }
    fn update(&self, info: Account) -> Result<()> {
        self.inner.update(info)
    }
    fn remove(&self, info: &Account) -> Result<()> {
        self.inner.remove(info)
    }
    fn online_friends(&self, username: &str) -> Result<Vec<String>> {
        self.inner.online_friends(username)
    }
    fn usernames_with_ip(&self, ip: &str) -> Result<Vec<Option<String>>> {
        self.inner.usernames_with_ip(ip)
    }
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}
fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn original_account_register_corpus_matches() {
    let key = RsaKey::reference_private();
    let mut cases = 0;
    for line in CORPUS.lines().filter(|line| !line.is_empty()) {
        let case: Value = serde_json::from_str(line).unwrap();
        let id = case["id"].as_str().unwrap();
        let storage = Arc::new(Recording::default());
        for name in strings(&case["taken"]) {
            let info = UserAccountInfo::create_default(1000).shared();
            info.lock().unwrap().username = name;
            storage.inner.store(info).unwrap();
        }
        // Development storage keeps the password as sent, as the
        // recording authenticator of the oracle sees it.
        let auth = Authenticator::new(
            Mode::Development {
                default_admin: false,
            },
            storage.clone(),
            Arc::new(Passwords::with_salt_source(4, || Ok([0; 16])).unwrap()),
        );
        let mut wire = vec![case["opcode"].as_u64().unwrap() as u8];
        wire.extend(hex(case["buffer"].as_str().unwrap()));
        let mut decoder = Decoder::new(64 * 1024, 32767);
        decoder.push(&wire).unwrap();
        let reply = match decoder.next_packet() {
            Ok(Some(Incoming::Registry(request))) => handle(&auth, request, &key, &|| 1000),
            Ok(Some(other)) => panic!("{id}: framed as {other:?}"),
            Ok(None) | Err(_) => None,
        };
        let replies: Vec<String> = reply
            .map(|reply| format!("{:02x}", reply.id()))
            .into_iter()
            .collect();
        let expected = strings(&case["replies"]);
        if WAITS_FOR_FRAME.contains(&id) {
            assert!(replies.is_empty(), "{id}");
        } else {
            assert_eq!(replies, expected, "{id}: replies");
        }
        assert_eq!(
            *storage.checked.lock().unwrap(),
            strings(&case["checked"]),
            "{id}: availability checks"
        );
        let created: Vec<(String, String)> = case["created"]
            .as_array()
            .unwrap()
            .iter()
            .map(|pair| {
                (
                    pair[0].as_str().unwrap().to_owned(),
                    pair[1].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            *storage.stored.lock().unwrap(),
            created,
            "{id}: stored accounts"
        );
        cases += 1;
    }
    assert_eq!(cases, 96);
}
