//! Pinned AccountRegister wire rules: the handshake opcodes 147 (details),
//! 186 (name check) and 36 (create), their framing, the RSA create block and
//! the one-byte RegistryResponse codes. Account storage stays in the server.
use crate::{Error, Result, buffer::Reader, login::RsaKey, login::server_string};

/// A name in a name check: AccountRegister reads at most this many bytes
/// before the terminator. The original reads the whole socket buffer; the
/// bound only limits what one connection can make the server hold.
pub const MAX_NAME_BYTES: usize = 64;

/// RegistryResponse ids, which the server writes as one byte.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Response {
    Success,
    ContactError,
    ServerBusy,
    CannotCreate,
    InvalidBirth,
    FutureBirth,
    BirthThisYear,
    BirthLastYear,
    InvalidCountry,
    NotAvailableUser,
    InvalidUsername,
    InvalidPassLength,
    InvalidPass,
    WeakPass,
    PassSimilarToUser,
}
impl Response {
    pub const fn id(self) -> u8 {
        match self {
            Self::Success => 2,
            Self::ContactError => 3,
            Self::ServerBusy => 7,
            Self::CannotCreate => 9,
            Self::InvalidBirth => 10,
            Self::FutureBirth => 11,
            Self::BirthThisYear => 12,
            Self::BirthLastYear => 13,
            Self::InvalidCountry => 14,
            Self::NotAvailableUser => 20,
            Self::InvalidUsername => 22,
            Self::InvalidPassLength => 30,
            Self::InvalidPass => 31,
            Self::WeakPass => 32,
            Self::PassSimilarToUser => 33,
        }
    }
}

/// One registry request as the handshake decoder frames it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Request {
    /// Opcode 147: date of birth and country. The original always answers
    /// Success without looking at them.
    Details {
        day: i32,
        month: i32,
        year: i32,
        country: i32,
    },
    /// Opcode 186: the raw name bytes, without the terminator.
    Name(Vec<u8>),
    /// Opcode 36: the bytes after the outer size byte (the RSA frame).
    Create(Vec<u8>),
}

/// Bytes the handshake needs for a registry packet starting at `input[0]`:
/// `Ok(None)` while more are needed.
pub fn frame_length(input: &[u8]) -> Result<Option<usize>> {
    match input.first() {
        Some(147) => Ok(Some(7)),
        Some(186) => match input[1..].iter().position(|b| *b == 0) {
            Some(end) if end <= MAX_NAME_BYTES => Ok(Some(end + 2)),
            Some(_) => Err(Error::new(1, "registry name exceeds limit")),
            None if input.len() - 1 > MAX_NAME_BYTES => {
                Err(Error::new(1, "registry name exceeds limit"))
            }
            None => Ok(None),
        },
        Some(36) => Ok(input.get(1).map(|size| 2 + usize::from(*size))),
        _ => Err(Error::new(0, "not a registry opcode")),
    }
}

/// Parses a complete frame (as [`frame_length`] measured it).
pub fn parse(packet: &[u8]) -> Result<Request> {
    let mut reader = Reader::new(packet);
    match reader.g1()? {
        147 => Ok(Request::Details {
            day: reader.g1b()?,
            month: reader.g1b()?,
            year: reader.g2b()?,
            country: reader.g2b()?,
        }),
        186 => Ok(Request::Name(reader.gjstr()?.to_vec())),
        36 => {
            reader.g1()?;
            Ok(Request::Create(reader.take(reader.remaining())?.to_vec()))
        }
        _ => Err(Error::new(0, "not a registry opcode")),
    }
}

/// AccountRegister's name rule: spaces to underscores, lower case, `|` removed.
pub fn normalize_name(raw: &[u8]) -> String {
    server_string(raw)
        .replace(' ', "_")
        .to_lowercase()
        .replace('|', "")
}

/// `[a-z0-9_]{1,12}`.
pub fn valid_name(name: &str) -> bool {
    (1..=12).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Opcode 186 before the storage lookup: `Err` is the reply, `Ok` the
/// normalized name to look up.
pub fn check_name(raw: &[u8]) -> std::result::Result<String, Response> {
    let name = normalize_name(raw);
    let length = name.encode_utf16().count();
    if length == 0 || length > 12 || !valid_name(&name) {
        return Err(Response::InvalidUsername);
    }
    Ok(name)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Create {
    pub name: String,
    pub password: String,
    pub affiliate: i32,
    pub day: i32,
    pub month: i32,
    pub year: i32,
    pub country: i32,
}

/// Opcode 36's block, read in the original's order: the revision and the
/// password and name rules answer before the rest of the block is read.
/// `Ok(Err(reply))` is a reply; `Err` is a block too short to read, which
/// the original leaves to its session error handling (no reply).
pub fn decode_create(frame: &[u8], key: &RsaKey) -> Result<std::result::Result<Create, Response>> {
    let mut outer = Reader::new(frame);
    let block = key.unframe(&mut outer)?;
    let mut reader = Reader::new(&block);
    if reader.g1b()? != 10 {
        return Ok(Err(Response::CannotCreate));
    }
    reader.g2()?;
    if reader.g2()? != 530 {
        return Ok(Err(Response::CannotCreate));
    }
    let name = normalize_name(reader.gjstr()?);
    reader.g4()?;
    let password = server_string(reader.gjstr()?);
    let length = password.encode_utf16().count();
    if !(5..=20).contains(&length) {
        return Ok(Err(Response::InvalidPassLength));
    }
    if password == name {
        return Ok(Err(Response::PassSimilarToUser));
    }
    if !valid_name(&name) {
        return Ok(Err(Response::InvalidUsername));
    }
    reader.g4()?;
    let affiliate = reader.g2b()?;
    let day = reader.g1b()?;
    let month = reader.g1b()?;
    reader.g4()?;
    let year = reader.g2b()?;
    let country = reader.g2b()?;
    reader.g4()?;
    Ok(Ok(Create {
        name,
        password,
        affiliate,
        day,
        month,
        year,
        country,
    }))
}

/// The client side of opcode 36, as CreateManager.createAccount writes it
/// (with fixed noise), for tests and tools. `name` is sent as text.
#[allow(clippy::too_many_arguments)]
pub fn encode_create(
    key: &RsaKey,
    name: &str,
    password: &str,
    day: u8,
    month: u8,
    year: u16,
    country: u16,
) -> Result<Vec<u8>> {
    let mut block = vec![10];
    block.extend_from_slice(&0u16.to_be_bytes());
    block.extend_from_slice(&530u16.to_be_bytes());
    block.extend_from_slice(name.as_bytes());
    block.push(0);
    block.extend_from_slice(&0i32.to_be_bytes());
    block.extend_from_slice(password.as_bytes());
    block.push(0);
    block.extend_from_slice(&0i32.to_be_bytes());
    block.extend_from_slice(&0u16.to_be_bytes());
    block.extend_from_slice(&[day, month]);
    block.extend_from_slice(&0i32.to_be_bytes());
    block.extend_from_slice(&year.to_be_bytes());
    block.extend_from_slice(&country.to_be_bytes());
    block.extend_from_slice(&0i32.to_be_bytes());
    let frame = key.frame(&block)?;
    let size = u8::try_from(frame.len()).map_err(|_| Error::new(0, "create block too long"))?;
    let mut out = vec![36, size];
    out.extend(frame);
    Ok(out)
}

/// The client side of opcode 186 with a text name.
pub fn encode_check_name(name: &str) -> Vec<u8> {
    let mut out = vec![186];
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_each_opcode() {
        assert_eq!(frame_length(&[147]).unwrap(), Some(7));
        assert_eq!(frame_length(&[186, b'a', b'b']).unwrap(), None);
        assert_eq!(frame_length(&[186, b'a', b'b', 0, 9]).unwrap(), Some(4));
        let mut long = vec![186];
        long.extend([b'a'; MAX_NAME_BYTES + 1]);
        assert!(frame_length(&long).is_err());
        assert_eq!(frame_length(&[36]).unwrap(), None);
        assert_eq!(frame_length(&[36, 5]).unwrap(), Some(7));
    }

    #[test]
    fn names_follow_account_register() {
        assert_eq!(check_name(b"Zezima Two"), Ok("zezima_two".into()));
        assert_eq!(check_name(b"a|b"), Ok("ab".into()));
        assert_eq!(check_name(b""), Err(Response::InvalidUsername));
        assert_eq!(check_name(b"thirteenchars"), Err(Response::InvalidUsername));
        assert_eq!(check_name(b"bad-name"), Err(Response::InvalidUsername));
    }

    #[test]
    fn create_block_round_trips_and_checks_in_order() {
        let public = RsaKey::reference_public();
        let private = RsaKey::reference_private();
        let wire = encode_create(&public, "New Player", "hunter22", 3, 4, 1990, 1).unwrap();
        let Request::Create(frame) = parse(&wire[..frame_length(&wire).unwrap().unwrap()]).unwrap()
        else {
            panic!("create")
        };
        let create = decode_create(&frame, &private).unwrap().unwrap();
        assert_eq!(create.name, "new_player");
        assert_eq!(create.password, "hunter22");
        assert_eq!(
            (create.day, create.month, create.year, create.country),
            (3, 4, 1990, 1)
        );

        let short = encode_create(&public, "player", "abc", 1, 1, 1990, 0).unwrap();
        let reply = decode_create(&short[2..], &private).unwrap();
        assert_eq!(reply, Err(Response::InvalidPassLength));
        let same = encode_create(&public, "player1", "player1", 1, 1, 1990, 0).unwrap();
        assert_eq!(
            decode_create(&same[2..], &private).unwrap(),
            Err(Response::PassSimilarToUser)
        );
        let bad = encode_create(&public, "bad-name", "secret1", 1, 1, 1990, 0).unwrap();
        assert_eq!(
            decode_create(&bad[2..], &private).unwrap(),
            Err(Response::InvalidUsername)
        );
        // A block the key cannot read becomes the original's [-1] substitute.
        assert_eq!(
            decode_create(&[], &private).unwrap(),
            Err(Response::CannotCreate)
        );
    }
}
