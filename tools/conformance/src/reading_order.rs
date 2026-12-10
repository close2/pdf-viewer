//! The ledger's reading list: every row with a note, ranked by the commit that last wrote that note.
//!
//! `doc/todo/01` states the standing task as an order rather than a list — `git blame
//! --line-porcelain doc/conformance/ledger.toml`, keyed by each `note = ` line, oldest first, with
//! clauses 7, 8, 9 and 11 before the interactive ones (ADRs 0455, 0465). A note nothing has
//! rewritten for longest is the one nothing has checked against the tree for longest, and a
//! settled status is a claim that nothing is owed, which no sweep can grep for.
//!
//! The order was a paragraph, and the round that first ran it over the settled rows wrote it as a
//! throwaway script; this module is that script made a program, so that two rounds quoting a rank
//! quote the same order (ADR 5629). It reads two things: the parsed [`Ledger`], which says which
//! row each line belongs to, and the porcelain `git blame` prints, which says which commit last
//! wrote each line. [`order`] is a pure function of the two, so the bin is the only part that
//! runs `git`.
//!
//! **What the order cannot see.** A reading that finds a note true and changes nothing in the row
//! leaves no commit on it, so the row keeps its rank. The order therefore says where the *oldest
//! unrewritten* notes are, not which rows nobody has read; a round resuming another's reading names
//! the clause it resumes from, never a rank alone (ADR 5629).

use std::collections::HashMap;

use crate::clause::ClauseNumber;
use crate::ledger::{Ledger, Status};

/// The clause families `doc/todo/01` reads first: syntax, graphics, text and transparency, the
/// clauses that decide whether a page is correct.
pub const TECHNICAL_FAMILIES: [u16; 4] = [7, 8, 9, 11];

/// One ledger row placed in the reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// The subclause the row is about.
    pub clause: ClauseNumber,
    /// Its status as the ledger states it now.
    pub status: Status,
    /// The 1-based ledger line of its `note = ` key.
    pub note_line: usize,
    /// The commit that last wrote that line, as `git blame` names it.
    pub commit: String,
    /// That commit's committer time, in seconds since the Unix epoch.
    pub time: i64,
    /// That commit's subject line.
    pub summary: String,
}

/// Why the porcelain could not be placed against the ledger.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A line of the porcelain is neither a header, a key, nor a text line.
    #[error("porcelain line {0} is not one git blame writes")]
    Porcelain(usize),
    /// A row has a note, but no blamed line of its span starts with `note = `.
    #[error("§{clause}: the row starting on line {line} has a note the blame does not show")]
    NoteNotBlamed {
        /// The row's clause.
        clause: ClauseNumber,
        /// The line the row starts on.
        line: usize,
    },
}

/// One blamed line: who last wrote it, and what it says.
struct Blamed {
    commit: String,
    text: String,
}

/// What porcelain says about a commit once, however many lines it wrote.
#[derive(Default)]
struct Commit {
    time: i64,
    summary: String,
}

/// Parses `git blame --line-porcelain`'s output into one entry per final line, 1-based.
fn parse_porcelain(porcelain: &str) -> Result<(Vec<Blamed>, HashMap<String, Commit>), Error> {
    let mut lines: Vec<Blamed> = Vec::new();
    let mut commits: HashMap<String, Commit> = HashMap::new();
    let mut current: Option<String> = None;
    for (number, line) in (1..).zip(porcelain.lines()) {
        if let Some(text) = line.strip_prefix('\t') {
            let commit = current.take().ok_or(Error::Porcelain(number))?;
            lines.push(Blamed {
                commit,
                text: text.to_owned(),
            });
        } else if current.is_none() {
            // A header: the commit, then the original and final line numbers.
            let commit = line.split(' ').next().unwrap_or_default();
            if commit.len() < 40 || !commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(Error::Porcelain(number));
            }
            commits.entry(commit.to_owned()).or_default();
            current = Some(commit.to_owned());
        } else if let Some(commit) = current.as_ref().and_then(|sha| commits.get_mut(sha)) {
            if let Some(time) = line.strip_prefix("committer-time ") {
                commit.time = time.parse().map_err(|_| Error::Porcelain(number))?;
            } else if let Some(summary) = line.strip_prefix("summary ") {
                summary.clone_into(&mut commit.summary);
            }
        }
    }
    Ok((lines, commits))
}

/// Places every row with a note by the commit that last wrote its `note = ` line, oldest first.
///
/// Ties — one commit writing many notes — keep the clauses' own order. `families` restricts the
/// list to rows under those top-level clauses; empty means every row, with
/// [`TECHNICAL_FAMILIES`] first and each half oldest first.
///
/// # Errors
///
/// [`Error::Porcelain`] where the text is not `git blame --line-porcelain`'s, and
/// [`Error::NoteNotBlamed`] where it is the blame of a different ledger than `ledger`.
pub fn order(ledger: &Ledger, porcelain: &str, families: &[u16]) -> Result<Vec<Placed>, Error> {
    let (lines, commits) = parse_porcelain(porcelain)?;
    let mut starts: Vec<usize> = ledger.rows.iter().map(|row| row.line).collect();
    starts.sort_unstable();
    let mut placed = Vec::new();
    for row in ledger.rows.iter().filter(|row| row.note.is_some()) {
        let family = row.clause.clause();
        if !families.is_empty() && !family.is_some_and(|number| families.contains(&number)) {
            continue;
        }
        let end = starts
            .iter()
            .copied()
            .find(|&start| start > row.line)
            .unwrap_or(lines.len().saturating_add(1));
        let not_blamed = || Error::NoteNotBlamed {
            clause: row.clause.clone(),
            line: row.line,
        };
        // Ledger lines are 1-based and `lines` is 0-based, so line `n` is `lines[n - 1]`.
        let (note_line, blamed) = (row.line..end)
            .filter_map(|number| Some((number, lines.get(number.checked_sub(1)?)?)))
            .find(|(_, blamed)| blamed.text.starts_with("note = "))
            .ok_or_else(not_blamed)?;
        let commit = commits.get(&blamed.commit).ok_or_else(not_blamed)?;
        placed.push(Placed {
            clause: row.clause.clone(),
            status: row.status,
            note_line,
            commit: blamed.commit.clone(),
            time: commit.time,
            summary: commit.summary.clone(),
        });
    }
    let technical_last = |placed: &Placed| {
        families.is_empty()
            && !placed
                .clause
                .clause()
                .is_some_and(|number| TECHNICAL_FAMILIES.contains(&number))
    };
    placed.sort_by(|a, b| {
        (technical_last(a), a.time, &a.commit, &a.clause).cmp(&(
            technical_last(b),
            b.time,
            &b.commit,
            &b.clause,
        ))
    });
    Ok(placed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    const OLD: &str = "1111111111111111111111111111111111111111";
    const NEW: &str = "2222222222222222222222222222222222222222";

    /// Three rows as the ledger writes them: a §12 row, then two §8 rows.
    const LEDGER: &str = "\
[[clause]]
clause = \"12.1\"
title = \"General\"
status = \"implemented\"
note = \"twelve\"

[[clause]]
clause = \"8.4.3\"
title = \"Details of graphics state parameters\"
status = \"implemented\"
note = \"newer\"

[[clause]]
clause = \"8.5.2\"
title = \"Path construction operators\"
status = \"implemented\"
note = \"older\"
";

    /// The porcelain for [`LEDGER`]: every line by `NEW` but the last row's note, by `OLD`.
    fn porcelain() -> String {
        let mut out = String::new();
        for (number, text) in (1_usize..).zip(LEDGER.lines()) {
            let commit = if text == "note = \"older\"" { OLD } else { NEW };
            let (time, summary) = if commit == OLD {
                (0, "the old reading")
            } else {
                (1_765_238_400, "the new reading")
            };
            let _ = write!(
                out,
                "{commit} {number} {number} 1\ncommitter-time {time}\nsummary {summary}\n\t{text}\n"
            );
        }
        out
    }

    fn clauses(placed: &[Placed]) -> Vec<String> {
        placed.iter().map(|row| row.clause.to_string()).collect()
    }

    /// The note's own commit decides the rank, oldest first, and the technical clauses come
    /// before §12 whatever their age.
    #[test]
    fn the_oldest_note_is_read_first_and_the_technical_clauses_lead() {
        let ledger = Ledger::parse(LEDGER).expect("the fixture is a ledger");
        let placed = order(&ledger, &porcelain(), &[]).expect("the porcelain is blame's");
        assert_eq!(clauses(&placed), ["8.5.2", "8.4.3", "12.1"]);
        assert_eq!(placed[0].note_line, 17);
        assert_eq!(placed[0].summary, "the old reading");
        assert_eq!(placed[1].commit, NEW);
    }

    /// A family named on the command line is the whole list.
    #[test]
    fn a_named_family_is_the_whole_list() {
        let ledger = Ledger::parse(LEDGER).expect("the fixture is a ledger");
        let placed = order(&ledger, &porcelain(), &[12]).expect("the porcelain is blame's");
        assert_eq!(clauses(&placed), ["12.1"]);
    }

    /// The blame of some other file is refused rather than ranked.
    #[test]
    fn the_blame_of_another_file_is_refused() {
        let ledger = Ledger::parse(LEDGER).expect("the fixture is a ledger");
        let other = format!("{OLD} 1 1 1\ncommitter-time 0\nsummary other\n\tnothing\n");
        assert!(matches!(
            order(&ledger, &other, &[]),
            Err(Error::NoteNotBlamed { .. })
        ));
        assert_eq!(
            order(&ledger, "not porcelain\n", &[]),
            Err(Error::Porcelain(1))
        );
    }
}
