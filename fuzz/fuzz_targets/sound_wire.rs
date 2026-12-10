//! Fuzzes the sound helper's two pipes from both sides: the orders the helper reads and the replies
//! the window reads (`quorra_sound::wire`, review 2307, S12).
//!
//! **Both ends are a parser over the other's bytes.** The window decodes sounds from a document
//! and writes their samples to a helper program of its own, which is what stands between the
//! decoded sound and the audio library; what the helper writes back is read by a window that holds
//! no confinement, so `read_reply` is a parser over bytes a subverted helper chose, and
//! `read_order` is the helper's over whatever reached its standard input.
//!
//! The input is read twice, once as a run of orders and once as a run of replies, each read to its
//! first end or refusal. Beyond never panicking — overflow checks stay on in this profile — three
//! properties:
//!
//! - **What decodes once decodes again to the same**, whether the run ended in an error or not.
//! - **What decodes re-encodes to the bytes it came from**: every order and reply read is written
//!   by its own writer, and the writers' output is exactly the prefix of the input the reader
//!   consumed. The one exception is a text cut for the wire, which the reader never produces past
//!   `MAX_TEXT`.
//! - **A decoded value lies inside its documented bound**: a run of samples inside `MAX_SAMPLES`
//!   and a text inside `MAX_TEXT`.
//!
//! A `SAMPLES` order states a count of up to `MAX_SAMPLES` and the reader reserves that many
//! samples before it reads one, so a run of this target under a memory limit is also a check that
//! a claim of 64 MiB costs the reader the claim and no more.

#![no_main]
#![expect(
    clippy::expect_used,
    reason = "a fuzz target states its properties by failing: `expect` is how a violated one reaches libFuzzer, and each message names the property"
)]

use libfuzzer_sys::fuzz_target;
use quorra_sound::wire::{
    MAX_SAMPLES, MAX_TEXT, Order, Reply, read_order, read_reply, write_complete, write_pause,
    write_play, write_reply, write_samples, write_sound, write_stop,
};

/// Writes `order` as the window does.
fn write_order(to: &mut Vec<u8>, order: &Order) {
    match order {
        Order::Sound => write_sound(to),
        Order::Samples(samples) => write_samples(to, samples),
        Order::Complete => write_complete(to),
        Order::Play {
            serial,
            from,
            frames,
        } => write_play(to, *serial, *from, *frames),
        Order::Pause => write_pause(to),
        Order::Stop => write_stop(to),
    }
    .expect("a vector takes every order");
}

fuzz_target!(|data: &[u8]| {
    let mut from = data;
    let mut orders = Vec::new();
    while let Ok(Some(order)) = read_order(&mut from) {
        if let Order::Samples(samples) = &order {
            assert!(samples.len() <= MAX_SAMPLES, "a sound past its bound");
        }
        orders.push(order);
    }
    let consumed = data.len().saturating_sub(from.len());
    let mut written = Vec::new();
    for order in &orders {
        write_order(&mut written, order);
    }
    assert_eq!(
        written.get(..),
        data.get(..written.len()),
        "the orders read are not the bytes they were read from"
    );
    assert!(
        written.len() <= consumed,
        "the orders written are more than were read"
    );
    // Compared by their bytes, not by `==`: a sample is any `f32` a worker wrote, NaN included,
    // and a NaN is unequal to itself however faithfully it was read.
    let mut again = data;
    let mut rewritten = Vec::new();
    while let Ok(Some(order)) = read_order(&mut again) {
        write_order(&mut rewritten, &order);
    }
    assert_eq!(
        written, rewritten,
        "the same orders read twice read differently"
    );

    let mut from = data;
    let mut replies = Vec::new();
    while let Ok(Some(reply)) = read_reply(&mut from) {
        if let Reply::Failed(why) | Reply::Refused { why, .. } = &reply {
            assert!(why.len() <= MAX_TEXT, "a text past its bound");
        }
        replies.push(reply);
    }
    let mut written = Vec::new();
    for reply in &replies {
        write_reply(&mut written, reply).expect("a vector takes every reply");
    }
    assert_eq!(
        written.get(..),
        data.get(..written.len()),
        "the replies read are not the bytes they were read from"
    );
    let mut again = data;
    let mut reread = Vec::new();
    while let Ok(Some(reply)) = read_reply(&mut again) {
        reread.push(reply);
    }
    assert_eq!(
        replies, reread,
        "the same replies read twice read differently"
    );
});
