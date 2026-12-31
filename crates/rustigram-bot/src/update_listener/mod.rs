/// Long-polling update source.
pub mod polling;
/// Reading and skipping updates, shared by both sources.
mod raw;
/// Axum-based webhook server.
pub mod webhook;
