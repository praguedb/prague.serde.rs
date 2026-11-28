//! Prague's MessagePack wire, both ways: a symmetric [`Encode`] and a
//! zero-alloc [`Decode`], with none of the `prague` crate's Kafka or cache
//! machinery. See the crate README for the wire contract and what
//! `praguec --emit plain` emits against it.

pub mod wire;

pub use wire::{Decode, Encode, Error};
