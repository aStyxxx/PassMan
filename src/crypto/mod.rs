//! Core cryptographic operations for PassMan.
//!
//! Provides key derivation using Argon2id, authenticated encryption
//! using XChaCha20-Poly1305, and automatic zeroization of sensitive buffers.
//!
//! Zeroization does not guarantee removal of all copies of sensitive
//! data from memory.

pub mod kdf;

pub mod cipher;
