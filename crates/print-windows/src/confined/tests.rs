//! The worker's calls carried over a pipe and answered by the broker's print system, in one
//! process: what `quorra-print --confined` does across two.

use std::sync::{Arc, Mutex, PoisonError};

use print_job::ticket::Paper;
use serde_json::json;

use super::{Brokered, answer, wire};
use crate::devmode::{Devmode, Seed};
use crate::dialog::{Answer, Choice, Request};
use crate::system::{BandJob, PrintSystem};
use print_job::capabilities::InputBin;

use crate::{Error, Job, QueueDefaults, Spooled};

/// A print system whose dialog answers what `answer` makes and keeps the requests it was opened with; every
/// other call is the answer of a system with no printers.
struct Dialog {
    answer: Box<dyn Fn() -> Result<Answer, Error> + Send>,
    opened: Arc<Mutex<Vec<Request>>>,
}

impl PrintSystem for Dialog {
    fn printers(&mut self) -> Result<Vec<String>, Error> {
        Err(Error::NotWindows)
    }
    fn default_printer(&mut self) -> Result<Option<String>, Error> {
        Err(Error::NotWindows)
    }
    fn queue_defaults(&mut self, _printer: &str) -> Result<QueueDefaults, Error> {
        Err(Error::NotWindows)
    }
    fn input_bins(&mut self, _printer: &str) -> Result<Vec<InputBin>, Error> {
        Err(Error::NotWindows)
    }
    fn takes_png(&mut self, _printer: &str, _sample: &[u8]) -> Result<bool, Error> {
        Err(Error::NotWindows)
    }
    fn choose(&mut self, request: &Request) -> Result<Answer, Error> {
        self.opened
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request.clone());
        (self.answer)()
    }
    fn ask(&mut self, _title: &str, _question: &str, _detail: &str) -> Result<bool, Error> {
        Err(Error::NotWindows)
    }
    fn spool(&mut self, _job: &Job<'_>) -> Result<Spooled, Error> {
        Err(Error::NotWindows)
    }
    fn spool_bands(&mut self, _job: &BandJob<'_>) -> Result<Spooled, Error> {
        Err(Error::NotWindows)
    }
}

/// The worker's side of a pipe pair whose broker answers one call with `system`, and the broker's
/// thread, which returns whether that call read.
fn brokered_by(mut system: Dialog) -> (Brokered, std::thread::JoinHandle<Result<(), String>>) {
    let (mut from_worker, to_broker) = std::io::pipe().expect("a pipe");
    let (from_broker, mut to_worker) = std::io::pipe().expect("a pipe");
    let broker = std::thread::spawn(move || {
        let frame = wire::read(&mut from_worker, 1 << 20)
            .map_err(|error| error.to_string())?
            .ok_or("no call")?;
        match answer(&frame, &mut system) {
            Ok((header, payload)) => {
                wire::write(&mut to_worker, &header, &payload).map_err(|error| error.to_string())
            }
            // The broker ends the job where a call does not read; the worker sees its pipe end.
            Err(error) => Err(error.to_string()),
        }
    });
    let worker = Brokered {
        input: Box::new(from_broker),
        output: Box::new(to_broker),
    };
    (worker, broker)
}

fn request() -> Request {
    Request {
        printer: "Office".to_owned(),
        seed: Seed {
            copies: Some(2),
            paper: Some(Paper::A4),
            ..Seed::default()
        },
        tray_ticket: None,
        pages: 5,
        ranges: vec![(2, 3)],
    }
}

/// ADR 5238: the worker's dialog is the broker's, opened on the request the worker read from the
/// document, and the reader's choice comes back whole — the `DEVMODE`'s bytes included, which are
/// the job's ticket (ADR 4541).
#[test]
fn the_dialog_is_opened_by_the_broker_and_its_choice_carried_to_the_worker() {
    fn choice() -> Answer {
        Answer::Print(Choice {
            printer: "Office".to_owned(),
            devmode: (0..=255).collect(),
            fields: Devmode {
                fields: 0x0000_0102,
                copies: 3,
                ..Devmode::default()
            },
            ranges: Some(vec![(4, 5)]),
            resolutions: vec![(600, 600)],
        })
    }
    let answers: [fn() -> Result<Answer, Error>; 3] = [
        || Ok(choice()),
        || Ok(Answer::Cancelled),
        || Err(Error::NotWindows),
    ];
    for answered in answers {
        let opened = Arc::new(Mutex::new(Vec::new()));
        let (mut worker, broker) = brokered_by(Dialog {
            answer: Box::new(answered),
            opened: Arc::clone(&opened),
        });
        assert_eq!(worker.choose(&request()), answered());
        assert_eq!(broker.join().expect("the broker's thread"), Ok(()));
        assert_eq!(
            *opened.lock().unwrap_or_else(PoisonError::into_inner),
            vec![request()]
        );
    }
}

/// ADR 5238: the broker does not open a dialog on a request the worker made outside the document,
/// and the job ends there rather than offering pages that are not in it.
#[test]
fn a_request_outside_the_document_is_refused_before_a_dialog_opens() {
    let opened = Arc::new(Mutex::new(Vec::new()));
    let (mut worker, broker) = brokered_by(Dialog {
        answer: Box::new(|| Ok(Answer::Cancelled)),
        opened: Arc::clone(&opened),
    });
    let outside = Request {
        ranges: vec![(4, 9)],
        ..request()
    };
    let said = worker.choose(&outside);
    assert!(matches!(said, Err(Error::Brokered(_))), "{said:?}");
    let refused = broker.join().expect("the broker's thread");
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.contains("inside the document")),
        "{refused:?}"
    );
    assert!(
        opened
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    );
    // The request as the worker wrote it, for the record of what was refused.
    assert_eq!(wire::request_to(&outside)["ranges"], json!([[4, 9]]));
}
