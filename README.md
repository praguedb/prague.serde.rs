# prague-serde

Prague's MessagePack wire, both ways: a symmetric [`Encode`] and a zero-alloc
[`Decode`], with none of the `prague` crate's Kafka or cache machinery. What
`praguec --lang rust --emit plain` emits code against.

The schemas it decodes for are `.prague` files — the extension is `prague`,
not protop, and no protop names appear in this crate.

## The wire

Same bytes as Prague, which are MessagePack with these conventions:

- A declaration is an array; a member with tag N sits at index N-1. Decoding
  iterates by index and skips every slot it does not know, so gaps reserved
  today and slots a newer producer adds decode as skips, not errors.
- Nil decodes as the default value for every type but `Option`, where it is
  `None`. Encoding writes what is there: `Option::None` is nil, every other
  value writes its value even when it is the default.
- The wire has one nil: MessagePack-CSharp writes the same bytes for a null
  reference and for a nullable with no value, so nullability is a schema
  decision, not a byte one. praguec maps a nullable member to `Option<T>` —
  its nil is `None` — and a non-nullable member to `T`, whose nil decodes to
  the default (a producer may write nil for a null reference whatever the
  declared non-nullability).
- `uuid` is its 36-character string; `timestamp` is a .NET `DateTime.ToBinary()`
  integer (ticks, low 62 bits); `date` is its day number since 0001-01-01;
  `decimal` is an invariant-culture string; `bytes` is MessagePack bin; a union
  is the two-element array `[kind, payload]`.

Any MessagePack reader or writer can produce or consume these bytes; the types
[`Uuid`], [`Timestamp`], [`Date`], [`Bytes`] and [`Raw`] exist because Rust has
no built-in with the right shape, not because the wire is private.

## Decode and encode are not symmetric in semantics

Decoding is lenient — nil means "no value, take the default" — because that is
what Prague's producers write for absent values. Encoding is literal — it
writes what the value holds, and only `Option::None` becomes nil — so that
what an encoder writes is always decodable and never lossy. The one
asymmetry this creates: decoding a timestamp with .NET kind bits reads them
and keeps the instant; encoding writes the plain ticks, which is a different
byte string for a value that came off a kind-flagged write. `decode(encode(x))
== x` always; `encode(decode(bytes)) == bytes` only for canonical inputs.
