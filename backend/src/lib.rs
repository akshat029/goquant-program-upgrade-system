// src/lib.rs
// Library entry point so `cargo test` and integration tests can import the crate.
//
// Re-export the main modules used by tests: api, service, solana_client, db, models.
//
// Keep this file minimal — main binary still lives in src/main.rs.

pub mod api;
pub mod service;
pub mod solana_client;
pub mod db;
pub mod models;
