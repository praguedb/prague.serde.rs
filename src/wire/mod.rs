//! What `praguec --lang rust --emit plain` emits code against: the [`Decode`]
//! and [`Encode`] traits, the MessagePack [`Reader`] and [`Writer`] they move
//! bytes with, and the types with no direct Rust equivalent on Prague's wire
//! ([`Uuid`], [`Decimal`], [`Timestamp`], [`Date`], [`Bytes`], [`Raw`]).
//! Application code rarely needs more than [`decode`] and [`encode`].

mod reader;
mod time;
mod types;
mod writer;

pub use reader::{Kind, Reader};
pub use rust_decimal::Decimal;
pub use time::{Date, Timestamp};
pub use types::{Bytes, Raw, Uuid};
pub use writer::Writer;

use std::fmt;

/// A value that does not decode, with where it failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    msg: String,
}

impl Error {
    pub fn new(msg: impl Into<String>) -> Self {
        Self { msg: msg.into() }
    }

    pub(crate) fn unexpected(want: &str, marker: u8) -> Self {
        Self::new(format!("expected {want}, found marker {marker:#04x}"))
    }

    /// The same error, located at slot `i` of `ty`: `Show[4]: …`.
    pub fn at(self, ty: &str, i: usize) -> Self {
        Self::new(format!("{ty}[{i}]: {}", self.msg))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg)
    }
}

impl std::error::Error for Error {}

/// A value read from MessagePack. praguec emits it for every declaration; the
/// scalars, `Option` and `Vec` have it here.
///
/// Nil decodes as the default value for every type but `Option`, where it is
/// `None`: a C# producer writes nil for a null reference whatever the member's
/// declared presence.
pub trait Decode: Sized {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error>;
}

/// The writing counterpart of [`Decode`]. Infallible: the writer grows its
/// buffer, allocation failure aborts, and there is no malformed input on this
/// side, so there is nothing to report. `praguec` emits it for every
/// declaration in plain mode; the scalars, `Option` and `Vec` have it here.
///
/// Encoding writes what the value holds: `Option::None` is nil, every other
/// value encodes its value even when it is the default. Decode is lenient
/// where encode is literal — that is the one asymmetry between the two, and
/// both directions of it are what the producers on the other side of the wire
/// expect.
pub trait Encode {
    fn encode(&self, w: &mut Writer);
}

/// Encoding through a reference, so `encode(&value)` needs no deref dance.
impl<T: Encode + ?Sized> Encode for &T {
    fn encode(&self, w: &mut Writer) {
        (**self).encode(w);
    }
}

/// Decodes one value from the start of `b`. Bytes after it are ignored, as
/// MessagePack-CSharp ignores them.
pub fn decode<T: Decode>(b: &[u8]) -> Result<T, Error> {
    let mut r = Reader::new(b);
    T::decode(&mut r)
}

/// Encodes one value as the whole of the output.
pub fn encode<T: Encode + ?Sized>(v: &T) -> Vec<u8> {
    let mut w = Writer::new();
    v.encode(&mut w);
    w.into_bytes()
}

macro_rules! nil_default {
    ($r:ident) => {
        if $r.try_nil()? {
            return Ok(Default::default());
        }
    };
}

impl Decode for bool {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_bool()
    }
}

impl Decode for i32 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_i32()
    }
}

impl Decode for i16 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_i16()
    }
}

impl Decode for i8 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_i8()
    }
}

impl Decode for u8 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_u8()
    }
}

impl Decode for u16 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_u16()
    }
}

impl Decode for u32 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_u32()
    }
}

impl Decode for u64 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_u64()
    }
}

impl Decode for i64 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_i64()
    }
}

impl Decode for f64 {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_f64()
    }
}

impl Decode for String {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        r.read_str().map(str::to_owned)
    }
}

impl<T: Decode> Decode for Option<T> {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        if r.try_nil()? {
            return Ok(None);
        }
        T::decode(r).map(Some)
    }
}

impl<T: Decode> Decode for Vec<T> {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        let n = r.read_array_len()?;
        // A hostile length cannot reserve more than the input could hold.
        let mut out = Vec::with_capacity(n.min(r.remaining().len()));
        for i in 0..n {
            out.push(T::decode(r).map_err(|e| e.at("list", i))?);
        }
        Ok(out)
    }
}

/// MessagePack-CSharp writes System.Decimal as its invariant-culture string
/// ("12.3400"), so that is the form read and written; numeric forms are taken
/// on decode too.
impl Decode for Decimal {
    fn decode(r: &mut Reader<'_>) -> Result<Self, Error> {
        nil_default!(r);
        match r.peek_kind()? {
            Kind::Str => {
                let s = r.read_str()?;
                s.parse()
                    .map_err(|e| Error::new(format!("decimal {s:?}: {e}")))
            }
            Kind::Float => {
                let f = r.read_f64()?;
                Decimal::try_from(f).map_err(|e| Error::new(format!("decimal {f}: {e}")))
            }
            _ => r.read_i64().map(Decimal::from),
        }
    }
}

impl Encode for bool {
    fn encode(&self, w: &mut Writer) {
        w.write_bool(*self);
    }
}

impl Encode for i32 {
    fn encode(&self, w: &mut Writer) {
        w.write_i32(*self);
    }
}

impl Encode for i16 {
    fn encode(&self, w: &mut Writer) {
        w.write_i64(i64::from(*self));
    }
}

impl Encode for i8 {
    fn encode(&self, w: &mut Writer) {
        w.write_i64(i64::from(*self));
    }
}

// The unsigned family takes write_u64, whose smallest-form choice for these
// values is the same bytes write_i64 would give: magnitude, not width.
impl Encode for u8 {
    fn encode(&self, w: &mut Writer) {
        w.write_u64(u64::from(*self));
    }
}

impl Encode for u16 {
    fn encode(&self, w: &mut Writer) {
        w.write_u64(u64::from(*self));
    }
}

impl Encode for u32 {
    fn encode(&self, w: &mut Writer) {
        w.write_u64(u64::from(*self));
    }
}

impl Encode for u64 {
    fn encode(&self, w: &mut Writer) {
        w.write_u64(*self);
    }
}

impl Encode for i64 {
    fn encode(&self, w: &mut Writer) {
        w.write_i64(*self);
    }
}

impl Encode for f64 {
    fn encode(&self, w: &mut Writer) {
        w.write_f64(*self);
    }
}

impl Encode for String {
    fn encode(&self, w: &mut Writer) {
        w.write_str(self);
    }
}

impl Encode for str {
    fn encode(&self, w: &mut Writer) {
        w.write_str(self);
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode(&self, w: &mut Writer) {
        match self {
            None => w.write_nil(),
            Some(v) => v.encode(w),
        }
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn encode(&self, w: &mut Writer) {
        w.write_array_len(self.len() as u32);
        for v in self {
            v.encode(w);
        }
    }
}

impl Encode for Decimal {
    fn encode(&self, w: &mut Writer) {
        // The invariant-culture string, scale included: "12.3400" stays
        // "12.3400". One small String, not a hot-path type.
        w.write_str(&self.to_string());
    }
}

/// Decodes one MessagePack value that must be the whole of `b`. Decode
/// ignores trailing bytes by default; this is the strict form, for testing
/// and for the places that frame values themselves.
pub fn exact<T: Decode>(b: &[u8]) -> Result<T, Error> {
    let mut r = Reader::new(b);
    let v = T::decode(&mut r)?;
    if !r.is_empty() {
        return Err(Error::new("trailing bytes after the value"));
    }
    Ok(v)
}

/// The arm of a union whose wire is `[arm, payload]`: reads the array header
/// and the arm. The caller decodes the payload and then calls [`union_end`].
/// A nil union is the caller's first arm, the convention `praguec` emits.
pub fn union_begin(r: &mut Reader<'_>, ty: &str) -> Result<(i32, usize), Error> {
    let n = r.read_array_len()?;
    if n < 2 {
        return Err(Error::new(format!(
            "{ty} is [arm, payload]; this array has {n} elements"
        )));
    }
    Ok((r.read_i32()?, n))
}

/// Skips what a union's array holds after its payload, for a later shape.
pub fn union_end(r: &mut Reader<'_>, n: usize) -> Result<(), Error> {
    for _ in 2..n {
        r.skip()?;
    }
    Ok(())
}

/// The arm of a union on the way out: the `[arm, payload]` array header and
/// the arm. The caller writes the payload next.
pub fn union_write(w: &mut Writer, arm: i32) {
    w.write_array_len(2);
    w.write_i32(arm);
}
