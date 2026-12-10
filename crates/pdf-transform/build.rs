//! Stamps this crate's confined protocol with the sources on both ends of its pipe, for its
//! greeting to carry (ADR 4123, `confined-transport/build_stamp.rs`): this crate's own, where the
//! encoders and decoders are, and `quorra-transform`'s, where the broker and the worker that speak
//! them are (ADR 5829).

#[path = "../confined-transport/build_stamp.rs"]
#[expect(
    dead_code,
    reason = "`emit` is the one-crate stamp; this crate's pipe has an end in the crate above it"
)]
mod build_stamp;

fn main() -> Result<(), String> {
    build_stamp::emit_with(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
        &["quorra-transform"],
    )
}
