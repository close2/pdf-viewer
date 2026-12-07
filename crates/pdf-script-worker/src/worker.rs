//! The confined side: confine, greet, then answer each run until the host closes its end.
//!
//! **Lockdown comes first**, before a byte of a script is read, for `viewer_confined::worker`'s
//! reason: a worker that read its first script and then confined itself would have run hostile
//! input unconfined, and that would look exactly like working code.
//!
//! **Nothing is asked of the machine before it**, which is what makes this worker's profile the
//! narrowest of the three: no thread pool is sized, no address space is read from `/proc` and no
//! font port is armed. The largest message it reads is a constant ([`MAX_RUN_BYTES`]) rather than
//! a budget derived from what the process already occupies, because its ceiling was itself sized
//! against that constant (ADR 1609).
//!
//! **Its frames are read with `read`, never `recvmsg`.** A descriptor sent beside a frame on a
//! socket is delivered only to a `recvmsg` that asks for it; to `read` the kernel discards it and
//! closes its copy, so a host — or anything that has taken one over — cannot hand this process a
//! file. `recvmsg` is off its allow-list, and that is the reason it can be.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{Read, StdinLock, StdoutLock, Write};
use std::rc::Rc;
use std::time::Duration;

use confined_transport::{frame, greeting};
use pdf_sandbox::lockdown::{self, Profile};
use pdf_script::wire::{decode_answer, encode_question};
use pdf_script::{Answer, Asker, Budget, Question, Realm};

use crate::form_wire::FRAME_FORM_RUN;
use crate::wire::{
    FRAME_ANSWER, FRAME_QUESTION, FRAME_RUN, IDENTITY, MAX_RUN_BYTES, Reply, decode_run,
    encode_reply,
};

mod form;

/// Most scripts one worker holds.
///
/// A form's scripts are one per field and trigger; the census's largest form has 1 418 fields, and
/// a worker is replaced, holding nothing, whenever it is killed. Past this the run is refused by
/// name rather than the table grown.
const MAX_HELD_SCRIPTS: usize = 8192;

/// Most bytes of script text one worker holds.
///
/// Counted against the address-space ceiling beside the engine's own allocations (ADR 1609): eight
/// mebibytes is eight of the largest script a run may carry, and some thousands of real ones.
const MAX_HELD_BYTES: usize = 8 << 20;

/// Runs the script worker to completion.
///
/// Confines this process with [`Profile::Script`], writes the greeting, then reads runs from
/// standard input and writes replies to standard output until the host closes its end.
///
/// # Errors
///
/// The confinement's, before the greeting — so the host sees a worker that never identified itself
/// rather than one it can trust — and a pipe's.
pub fn serve() -> Result<(), std::io::Error> {
    let confinement = lockdown::apply_for(Profile::Script).map_err(std::io::Error::other)?;

    let pipes = Rc::new(RefCell::new(Pipes {
        input: std::io::stdin().lock(),
        output: std::io::stdout().lock(),
    }));
    {
        let mut pipes = pipes.borrow_mut();
        pipes
            .output
            .write_all(&greeting::encode(&IDENTITY, confinement))?;
        pipes.output.flush()?;
    }

    let asker: Rc<dyn Asker> = Rc::new(Wire {
        pipes: Rc::clone(&pipes),
    });
    let mut held = Held::default();
    let mut realm = None;
    // The form's JavaScript realm, apart from the document's: a form's scripts see its containers
    // and the document's scripts its fields (ADR 2545).
    let mut form_realm = None;
    loop {
        let incoming = read_frame(&mut pipes.borrow_mut().input)?;
        let Some(incoming) = incoming else {
            break;
        };
        let reply = match incoming {
            // A form's script is a conversation with the host rather than a request and an
            // outcome, and it writes its own end (ADR 2524).
            Incoming::Frame {
                kind: FRAME_FORM_RUN,
                payload,
            } => {
                form::serve_run(&pipes, &mut form_realm, &payload)?;
                continue;
            }
            Incoming::Frame { kind, payload } => {
                answer(&mut held, &mut realm, &asker, kind, &payload)
            }
            Incoming::TooLarge { length } => Reply::Refused(format!(
                "a run of {length} bytes is past the {MAX_RUN_BYTES} this worker reads"
            )),
        };
        let (kind, bytes) = encode_reply(&reply);
        write_frame(&mut pipes.borrow_mut().output, kind, &bytes)?;
    }
    Ok(())
}

/// The worker's two pipes, shared by the loop that reads runs and the asker that puts a script's
/// question while a run is under way.
struct Pipes {
    /// Standard input, locked for the process's life: nothing else reads it.
    input: StdinLock<'static>,
    /// Standard output, likewise.
    output: StdoutLock<'static>,
}

/// Writes one frame and flushes it.
fn write_frame(output: &mut impl Write, kind: u8, bytes: &[u8]) -> Result<(), std::io::Error> {
    output.write_all(&frame::header(kind, bytes.len()))?;
    output.write_all(bytes)?;
    output.flush()
}

/// The worker's asker: the question goes to the host as a [`FRAME_QUESTION`], and the script is
/// held in its call until the host's [`FRAME_ANSWER`] comes back (ADR 1627).
///
/// The host has already returned from the run that asked — a host's thread never waits on a person
/// (ADR 1628) — so nothing else crosses until the answer does: the host queues every later trigger
/// of this document behind the question. A frame of any other kind where the answer should be, a
/// pipe that fails, or an input that ends is a question nobody can answer, and the script is
/// answered as a closed dialogue answers.
struct Wire {
    /// The pipes.
    pipes: Rc<RefCell<Pipes>>,
}

impl std::fmt::Debug for Wire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Wire")
    }
}

impl Asker for Wire {
    fn ask(&self, question: &Question) -> Answer {
        let Ok(mut pipes) = self.pipes.try_borrow_mut() else {
            return Answer::Unanswerable;
        };
        if write_frame(
            &mut pipes.output,
            FRAME_QUESTION,
            &encode_question(question),
        )
        .is_err()
        {
            return Answer::Unanswerable;
        }
        match read_frame(&mut pipes.input) {
            Ok(Some(Incoming::Frame {
                kind: FRAME_ANSWER,
                payload,
            })) => decode_answer(&payload).unwrap_or(Answer::Unanswerable),
            _ => Answer::Unanswerable,
        }
    }
}

/// One frame, or the fact that it was past [`MAX_RUN_BYTES`].
#[derive(Debug)]
enum Incoming {
    /// A frame, whole.
    Frame {
        /// Its kind.
        kind: u8,
        /// Its bytes.
        payload: Vec<u8>,
    },
    /// A frame too large to read, whose bytes have been read past so that the next frame begins
    /// where the host thinks it does.
    TooLarge {
        /// What the header said.
        length: usize,
    },
}

/// Reads one frame, or `None` at the end of input.
///
/// The length is checked before anything is allocated from it: it is the host's claim, and a
/// worker whose host has been taken over is the case the bound is for.
fn read_frame(input: &mut impl Read) -> Result<Option<Incoming>, std::io::Error> {
    let mut header = [0u8; frame::HEADER_LEN];
    match input.read_exact(&mut header) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(error),
    }
    let Some((kind, length)) = frame::parse_header(header) else {
        return Err(std::io::Error::other(
            "a frame whose length this build does not read",
        ));
    };
    if length > MAX_RUN_BYTES {
        let skipped = std::io::copy(
            &mut input.take(u64::try_from(length).unwrap_or(u64::MAX)),
            &mut std::io::sink(),
        )?;
        if skipped < u64::try_from(length).unwrap_or(u64::MAX) {
            return Ok(None);
        }
        return Ok(Some(Incoming::TooLarge { length }));
    }
    let mut payload = vec![0u8; length];
    input.read_exact(&mut payload)?;
    Ok(Some(Incoming::Frame { kind, payload }))
}

/// The scripts this worker holds, by the index the host gave each.
#[derive(Debug, Default)]
struct Held {
    /// Each script's text.
    scripts: BTreeMap<u32, String>,
    /// Their bytes, together.
    bytes: usize,
}

impl Held {
    /// Holds `text` under `index`, replacing what the index held; or the sentence saying why not.
    fn hold(&mut self, index: u32, text: String) -> Result<(), String> {
        let replaced = self.scripts.get(&index).map_or(0, String::len);
        let bytes = self
            .bytes
            .saturating_sub(replaced)
            .saturating_add(text.len());
        if bytes > MAX_HELD_BYTES {
            return Err(format!(
                "this worker holds {} bytes of scripts and the script given index {index} would \
                 take it past {MAX_HELD_BYTES}",
                self.bytes
            ));
        }
        if replaced == 0
            && !self.scripts.contains_key(&index)
            && self.scripts.len() >= MAX_HELD_SCRIPTS
        {
            return Err(format!(
                "this worker holds {MAX_HELD_SCRIPTS} scripts, which is as many as it holds"
            ));
        }
        self.scripts.insert(index, text);
        self.bytes = bytes;
        Ok(())
    }
}

/// The document's realm and the wall-clock budget it was built under.
struct DocumentRealm {
    /// The realm every run of the document's scripts evaluates in.
    realm: Realm,
    /// The wall the first run stated, which every run of this realm is held to (ADR 5014).
    wall: Duration,
}

/// Answers one frame, in the document's realm, which the first run constructs.
///
/// One realm for the worker's whole life, because a worker serves one document: what that
/// document's library defined at the open is what a field's script calls later (ADR 1602). A
/// refusal is a reply rather than an error: a host that sent something this worker does not run
/// keeps its worker, and only a broken pipe ends one.
///
/// **The realm is built under `Budget::FIELD_EVENT` with the first run's wall** (ADR 5014): the
/// host states the wall, as it states the deadline it kills at, and every other budget is the
/// worker's own. One host states one wall for a worker's life, so a run stating another is refused
/// rather than run under a budget it did not ask for.
fn answer(
    held: &mut Held,
    realm: &mut Option<DocumentRealm>,
    asker: &Rc<dyn Asker>,
    kind: u8,
    payload: &[u8],
) -> Reply {
    if kind != FRAME_RUN {
        return Reply::Refused(format!(
            "a frame of kind {kind} is not one this worker reads"
        ));
    }
    let run = match decode_run(payload) {
        Ok(run) => run,
        Err(error) => return Reply::Refused(format!("the run does not decode: {error}")),
    };
    if let Some((index, text)) = run.new_script
        && let Err(sentence) = held.hold(index, text)
    {
        return Reply::Refused(sentence);
    }
    let Some(text) = held.scripts.get(&run.script) else {
        return Reply::Refused(format!(
            "the run names script {}, which this worker does not hold",
            run.script
        ));
    };
    let request = pdf_script::Request {
        script: text.clone(),
        ..run.request
    };
    if realm.is_none() {
        let budget = Budget {
            wall: run.wall,
            ..Budget::FIELD_EVENT
        };
        match Realm::with_asker(budget, Rc::clone(asker)) {
            Ok(constructed) => {
                *realm = Some(DocumentRealm {
                    realm: constructed,
                    wall: run.wall,
                });
            }
            Err(why) => return Reply::Refused(why),
        }
    }
    match realm.as_mut() {
        Some(document) if document.wall != run.wall => Reply::Refused(format!(
            "the run states a wall-time budget of {} ms, and this worker's realm holds every run \
             to the {} ms its first run stated",
            run.wall.as_millis(),
            document.wall.as_millis()
        )),
        Some(document) => Reply::Outcome(document.realm.run(&request)),
        None => Reply::Refused("the realm could not be constructed".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use pdf_script::Ending;

    use std::rc::Rc;

    use pdf_script::{Asker, Nobody};

    use super::{Held, Incoming, MAX_HELD_BYTES, answer, read_frame};

    /// The asker of a test that puts no question.
    fn nobody() -> Rc<dyn Asker> {
        Rc::new(Nobody)
    }
    use crate::wire::tests::request;
    use crate::wire::{DEFAULT_WALL, FRAME_RUN, MAX_RUN_BYTES, Reply, Run, encode_run};

    /// A script crosses once and is run by its index after that, in this process — the part of
    /// the worker that is not its confinement.
    #[test]
    fn a_script_held_once_is_run_by_its_index() {
        let mut held = Held::default();
        let first = Run {
            new_script: Some((0, "event.value = '<' + event.value + '>';".to_owned())),
            script: 0,
            request: request(),
            wall: DEFAULT_WALL,
        };
        let mut realm = None;
        let Reply::Outcome(outcome) = answer(
            &mut held,
            &mut realm,
            &nobody(),
            FRAME_RUN,
            &encode_run(&first),
        ) else {
            panic!("the first run is answered with an outcome");
        };
        assert_eq!(outcome.value.as_deref(), Some("<12>"));
        let again = Run {
            new_script: None,
            ..first
        };
        let Reply::Outcome(outcome) = answer(
            &mut held,
            &mut realm,
            &nobody(),
            FRAME_RUN,
            &encode_run(&again),
        ) else {
            panic!("the second run is answered with an outcome");
        };
        assert_eq!(outcome.ending, Ending::Finished);
        assert_eq!(outcome.value.as_deref(), Some("<12>"));

        // The realm holds the wall its first run stated, and one host states one wall for a
        // worker's life, so a run stating another is refused by name rather than run under a
        // budget it did not ask for (ADR 5014).
        let elsewhere = Run {
            wall: DEFAULT_WALL.saturating_mul(2),
            ..again
        };
        let reply = answer(
            &mut held,
            &mut realm,
            &nobody(),
            FRAME_RUN,
            &encode_run(&elsewhere),
        );
        assert!(
            matches!(&reply, Reply::Refused(sentence) if sentence.contains("200 ms")),
            "{reply:?}"
        );
    }

    #[test]
    fn a_run_naming_a_script_not_held_is_refused_by_name() {
        let run = Run {
            new_script: None,
            script: 3,
            request: request(),
            wall: DEFAULT_WALL,
        };
        let reply = answer(
            &mut Held::default(),
            &mut None,
            &nobody(),
            FRAME_RUN,
            &encode_run(&run),
        );
        assert!(
            matches!(&reply, Reply::Refused(sentence) if sentence.contains("script 3")),
            "{reply:?}"
        );
    }

    #[test]
    fn the_held_scripts_are_bounded_in_bytes() {
        let mut held = Held::default();
        let script = "x".repeat(1 << 20);
        for index in 0..8 {
            held.hold(index, script.clone()).expect("eight fit");
        }
        assert_eq!(held.bytes, MAX_HELD_BYTES);
        assert!(held.hold(8, script.clone()).is_err());
        held.hold(0, "y".to_owned())
            .expect("a replacement frees its bytes");
        assert!(held.hold(8, "z".repeat(1 << 19)).is_ok());
    }

    /// A frame past the bound is read past rather than read in, and the next frame is still found.
    #[test]
    fn a_frame_past_the_bound_is_read_past_and_the_next_is_found() {
        let length = MAX_RUN_BYTES + 1;
        let mut bytes = confined_transport::frame::header(FRAME_RUN, length).to_vec();
        bytes.resize(bytes.len() + length, 0);
        bytes.extend_from_slice(&confined_transport::frame::header(FRAME_RUN, 1));
        bytes.push(9);
        let mut input = bytes.as_slice();
        assert!(matches!(
            read_frame(&mut input).expect("reads"),
            Some(Incoming::TooLarge { length: told }) if told == length
        ));
        assert!(matches!(
            read_frame(&mut input).expect("reads"),
            Some(Incoming::Frame { kind: FRAME_RUN, payload }) if payload == [9]
        ));
        assert!(read_frame(&mut input).expect("reads").is_none());
    }
}
