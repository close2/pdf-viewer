use super::{may_fetch_revocation, revocation_fetched};
use crate::policy::{Sending, Submissions};

fn locations() -> Vec<String> {
    vec![
        "http://crl.example.test/root.crl".to_owned(),
        "http://ocsp.example.test/responder/MEMw".to_owned(),
    ]
}

/// The four levels, `ask` naming every URL, and nothing to fetch refused before any of them.
#[test]
fn the_submissions_level_decides_and_ask_names_every_location() {
    let Sending::Ask(question) = may_fetch_revocation(&locations(), Submissions::Ask) else {
        panic!("ask puts the question");
    };
    for url in locations() {
        assert!(question.reasons.contains(&url), "{}", question.reasons);
    }
    assert!(matches!(
        may_fetch_revocation(&locations(), Submissions::Refuse),
        Sending::Refuse(_)
    ));
    assert!(matches!(
        may_fetch_revocation(&locations(), Submissions::Warn),
        Sending::Warn(_)
    ));
    assert!(matches!(
        may_fetch_revocation(&locations(), Submissions::Send),
        Sending::Send
    ));
    assert!(matches!(
        may_fetch_revocation(&[], Submissions::Send),
        Sending::Refuse(_)
    ));
}

/// The default level is `ask` (`doc/questions/A98`), so a reader who changed nothing is asked.
#[test]
fn a_reader_who_set_nothing_is_asked() {
    assert!(matches!(
        may_fetch_revocation(&locations(), Submissions::default()),
        Sending::Ask(_)
    ));
}

/// A server's refusal is said and reads nothing.
#[test]
fn an_answer_that_is_not_a_success_is_said_and_not_read() {
    let said = revocation_fetched(
        "http://crl.example.test/root.crl",
        &Ok(crate::submit::Response {
            status: 404,
            media_type: None,
            location: None,
            body: Vec::new(),
        }),
        None,
    );
    assert!(said.to_string().contains("nothing was read"), "{said}");
}
