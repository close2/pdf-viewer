//! Stamps this crate's confined protocol with the sources on both ends of its pipe, for its
//! greeting to carry (ADR 4123, `confined-transport/build_stamp.rs`).

#[path = "../confined-transport/build_stamp.rs"]
mod build_stamp;

fn main() -> Result<(), String> {
    build_stamp::emit(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
}
