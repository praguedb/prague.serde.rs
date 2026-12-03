# prague-serde (archived)

This crate moved into [praguedb](https://crates.io/crates/praguedb) 0.3.0: its `wire` module is
Prague's MessagePack wire in both directions, and with default features off it is the whole crate.

```toml
praguedb = { version = "0.3", default-features = false }
```

`praguec generate --lang rust --emit plain` emits against it. See
[prague.rs](https://github.com/praguedb/prague.rs#plain-types).
