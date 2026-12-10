//! Delay-loads, for `quorra-transform-worker` alone, the libraries the worker imports and never
//! calls (ADRs 5437, 5478, `windows-sandbox/delay_load.rs`). The worker's build stamp is not
//! made here: the wire it speaks is `pdf-transform::confined`'s, whose build script stamps it
//! (ADR 4123, ADR 5829).

#[path = "../windows-sandbox/delay_load.rs"]
mod delay_load;

fn main() {
    delay_load::delay_unused_imports("quorra-transform-worker");
}
