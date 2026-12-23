//! A client for AccountRegister's requests (opcodes 147, 186 and 36): one
//! request per connection, as the original client sends them, and the
//! one-byte reply. The bytes come from `rs09_protocol::registry`.
use crate::Chunk;
use bytes::Bytes;
use rs09_protocol::{
    login::RsaKey,
    registry::{Response, encode_check_name, encode_create},
};
use std::{io, net::SocketAddr, time::Duration};

/// Sends one registry request and returns the reply byte.
pub async fn request(address: SocketAddr, websocket: bool, bytes: Vec<u8>) -> io::Result<u8> {
    let (mut reader, mut writer) = crate::connect(address, websocket, 64 * 1024).await?;
    writer.write(Bytes::from(bytes)).await?;
    loop {
        match tokio::time::timeout(Duration::from_secs(20), reader.read())
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "no registry reply"))??
        {
            Chunk::Binary(bytes) if !bytes.is_empty() => return Ok(bytes[0]),
            Chunk::Binary(_) => {}
            Chunk::Text => return Err(io::Error::other("binary registry reply required")),
            Chunk::Closed => return Err(io::ErrorKind::UnexpectedEof.into()),
        }
    }
}

/// What the title screen's create flow sends after its date-of-birth
/// panel: the name check, then the create request (date of birth
/// 1 January 1990, country 0). Returns the first reply that is not Success,
/// or Success.
pub async fn create_account(
    address: SocketAddr,
    websocket: bool,
    key: &RsaKey,
    name: &str,
    password: &str,
) -> io::Result<u8> {
    let checked = request(address, websocket, encode_check_name(name)).await?;
    if checked != Response::Success.id() {
        return Ok(checked);
    }
    let block = encode_create(key, name, password, 1, 1, 1990, 0).map_err(io::Error::other)?;
    request(address, websocket, block).await
}
