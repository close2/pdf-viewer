//! Identity names for a modified program: Liberation's reserved name (owner answer A550), and every
//! identity of a face whose reserved names this program cannot read (ADR 5493).
//!
//! The SIL OFL's reserved name applies to the modified font's identity, not to its copyright
//! and licence records. OpenType's `name` records may share storage; changed identities therefore
//! get their own strings, leaving legal notices and language-tag records untouched.

use crate::sfnt;
use crate::substitute::Format;

/// Renames Liberation identity records to `QuorraText`, preserving styles and legal notices.
///
/// Call only after modifying an sfnt program. Other names are retained; the PDF dictionary's
/// name is not used as evidence about the program. Returns `None` for a malformed name table or
/// a replacement whose string offset cannot be represented. Every sfnt checksum is repaired.
#[must_use]
pub fn liberation(program: &[u8]) -> Option<Vec<u8>> {
    let old: Vec<u8> = "Liberation"
        .encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect();
    let new: Vec<u8> = "QuorraText"
        .encode_utf16()
        .flat_map(u16::to_be_bytes)
        .collect();
    let names = name_table(program, |_, bytes| {
        let mut replacement = bytes.to_vec();
        replace(&mut replacement, b"Liberation", b"QuorraText");
        replace(&mut replacement, &old, &new);
        (replacement != bytes).then_some(replacement)
    })?;
    match names {
        Names::Rewritten(names) => sfnt::with_name_table(program, names),
        Names::Unchanged => Some(program.to_vec()),
    }
}

/// Every identity record of a modified program whose licence this program cannot read for the
/// names it reserves stated as `QuorraText`, its style records, copyright and licence kept (ADR
/// 5493).
///
/// The SIL Open Font License reserves names a face's own copyright holder chose, and the Bitstream
/// Vera licence its fonts descend from reserves "Bitstream" and "Vera" in any modified copy; no
/// record a face carries says which names those are. So a face that is not one this program ships
/// keeps none of its identity once modified: the family, the full and PostScript names, the unique
/// identifier and every typographic, compatible, CID and variation name are this program's, and the
/// subfamily and its typographic and WWS forms — "Regular", "Bold" — stay, because they name a style
/// rather than a face. An OpenType program's `CFF ` table names the face too — its Name INDEX
/// and its Top DICT's `FullName` and `FamilyName` (Adobe Technical Note #5176) — and those
/// strings are stated as this program's name as well, each at its own length, so that no offset
/// the table states moves. Returns `None` where [`liberation`] would, or where the `CFF ` table's
/// indexes cannot be read.
#[must_use]
pub fn own(program: &[u8]) -> Option<Vec<u8>> {
    let tables = sfnt::sfnt_tables(program)?;
    let mut replacements: Vec<(&[u8; 4], Vec<u8>)> = Vec::new();
    if let Names::Rewritten(names) = name_table(program, |(platform, encoding, id), bytes| {
        if matches!(id, 2 | 17 | 22) {
            return None;
        }
        // Macintosh records and the Windows multi-byte encodings state ASCII as itself; the
        // Unicode platform and the Windows Unicode encodings state UTF-16BE (OpenType's `name`
        // table, its platform and encoding IDs).
        let single_byte = platform == 1 || (platform == 3 && (2..=6).contains(&encoding));
        let text = |ours: &[u8]| -> Vec<u8> {
            if single_byte {
                ours.to_vec()
            } else {
                ours.iter().flat_map(|byte| [0, *byte]).collect()
            }
        };
        // A §9.9.2 subset tag names the subset rather than the face, and stays in front.
        let tag = (0..7)
            .map(|at: usize| {
                if single_byte {
                    bytes.get(at).copied()
                } else {
                    match bytes.get(at.checked_mul(2)?..at.checked_mul(2)?.checked_add(2)?) {
                        Some(&[0, byte]) => Some(byte),
                        _ => None,
                    }
                }
            })
            .collect::<Option<Vec<u8>>>()
            .filter(|head| is_subset_tag(head));
        let mut replacement = tag.map_or_else(Vec::new, |head| text(&head));
        replacement.extend(text(b"QuorraText"));
        (replacement != bytes).then_some(replacement)
    })? {
        replacements.push((b"name", names));
    }
    if let Some(&(at, length)) = tables.get(b"CFF ".as_slice()) {
        let cff = program.get(at..at.checked_add(length)?)?;
        let renamed = cff_own(cff)?;
        if renamed != cff {
            replacements.push((b"CFF ", renamed));
        }
    }
    if replacements.is_empty() {
        return Some(program.to_vec());
    }
    sfnt::with_tables(program, &replacements)
}

/// [`own`] for a modified program of `format`: an `sfnt` as [`own`] states it, and a bare Compact
/// Font Format program — the archive's CID-keyed subset of a machine's `CFF ` face (ADR 2828) — by
/// the same strings of its own table (ADR 5517). Returns `None` where [`own`] would, or where the
/// bare program's indexes cannot be read.
#[must_use]
pub fn own_as(program: &[u8], format: Format) -> Option<Vec<u8>> {
    match format {
        Format::Sfnt => own(program),
        Format::BareCff => cff_own(program),
    }
}

/// [`own_as`] for a §9.9.2 subset its dictionaries name `name`, and the name they are to state of
/// the renamed copy (ADR 5517).
///
/// The subset's tag stays in front of every renamed identity, since it names the subset and not the
/// face. A bare compact font's dictionaries state its Name INDEX entry, which Table 117 makes a Type
/// 0 `CIDFont`'s `/BaseFont` ("the value of the `CIDFontName` entry in the `CIDFont` program"); an
/// `sfnt`'s state the tag and its renamed PostScript name, §9.6.3's derivation that Table 117 gives
/// a Type 2 `CIDFont`. Returns `None` where [`own_as`] would, or a renamed Name INDEX does not read.
#[must_use]
pub fn own_subset(program: &[u8], format: Format, name: &str) -> Option<(Vec<u8>, String)> {
    let renamed = own_as(program, format)?;
    let stated = match format {
        Format::BareCff => {
            let (names, _) = cff_index(&renamed, usize::from(*renamed.get(2)?))?;
            let &(start, end) = names.first()?;
            // not a repair: a name that is not text cannot be stated as a PDF name, so the
            // caller is told none could be given rather than handed one this program made up.
            String::from_utf8(renamed.get(start..end)?.to_vec()).ok()?
        }
        Format::Sfnt => match name.get(..7) {
            Some(tag) if is_subset_tag(tag.as_bytes()) => format!("{tag}QuorraText"),
            _ => "QuorraText".to_owned(),
        },
    };
    Some((renamed, stated))
}

/// Whether seven bytes are §9.9.2's subset tag: "exactly six uppercase letters" and a plus sign.
fn is_subset_tag(head: &[u8]) -> bool {
    head.len() == 7
        && head
            .get(..6)
            .is_some_and(|letters| letters.iter().all(u8::is_ascii_uppercase))
        && head.get(6) == Some(&b'+')
}

/// A Compact Font Format table with its font's name and its Top DICT's `FullName` (operator 2)
/// and `FamilyName` (operator 3) strings, and a CID-keyed font's Font DICTs' `FontName` (12 38),
/// written over with `QuorraText`, repeated or cut to each string's own length; `None` where an
/// INDEX does not read.
///
/// Adobe Technical Note #5176 lays the table out as a header, the Name INDEX, the Top DICT INDEX
/// and the String INDEX in that order, and a string identifier of 391 or more names the String
/// INDEX's entry that many less 391; lower ones are the standard strings, which name no face. A
/// CID-keyed font's Top DICT gives the offset of its Font DICT INDEX (`FDArray`, 12 36), and each
/// Font DICT names its part of the face (`FontName`).
fn cff_own(cff: &[u8]) -> Option<Vec<u8>> {
    let mut out = cff.to_vec();
    let (names, after_names) = cff_index(cff, usize::from(*cff.get(2)?))?;
    let (tops, after_tops) = cff_index(cff, after_names)?;
    let (strings, _) = cff_index(cff, after_tops)?;
    let mut written: Vec<(usize, usize)> = names;
    for &(start, end) in &tops {
        let top = cff.get(start..end)?;
        let mut sids = identity_strings(top);
        if let Some(&fd_array) = numbers_of(top, OP_FD_ARRAY).first() {
            let (fonts, _) = cff_index(cff, fd_array)?;
            for (font_start, font_end) in fonts {
                sids.extend(numbers_of(cff.get(font_start..font_end)?, OP_FONT_NAME));
            }
        }
        for sid in sids {
            if let Some(index) = sid.checked_sub(391) {
                written.push(*strings.get(index)?);
            }
        }
    }
    for (start, end) in written {
        // A §9.9.2 subset tag names the subset rather than the face, and stays in front.
        let tagged = cff
            .get(start..end)
            .and_then(|name| name.get(..7))
            .is_some_and(is_subset_tag);
        let start = if tagged { start.checked_add(7)? } else { start };
        for (byte, ours) in out
            .get_mut(start..end)?
            .iter_mut()
            .zip(b"QuorraText".iter().cycle())
        {
            *byte = *ours;
        }
    }
    Some(out)
}

/// The spans of each item of the CFF INDEX at `at`, and where the INDEX ends.
fn cff_index(data: &[u8], at: usize) -> Option<(Vec<(usize, usize)>, usize)> {
    let count = usize::from(word(data, at)?);
    if count == 0 {
        return Some((Vec::new(), at.checked_add(2)?));
    }
    let size = usize::from(*data.get(at.checked_add(2)?)?);
    if !(1..=4).contains(&size) {
        return None;
    }
    let offsets = at.checked_add(3)?;
    // Offsets count from the byte before the data, so the first is 1.
    let base = offsets
        .checked_add(count.checked_add(1)?.checked_mul(size)?)?
        .checked_sub(1)?;
    let offset = |item: usize| -> Option<usize> {
        let from = offsets.checked_add(item.checked_mul(size)?)?;
        let bytes = data.get(from..from.checked_add(size)?)?;
        let value = bytes
            .iter()
            .fold(0usize, |value, byte| (value << 8) | usize::from(*byte));
        base.checked_add(value)
    };
    let mut items = Vec::with_capacity(count);
    for item in 0..count {
        let (start, end) = (offset(item)?, offset(item.checked_add(1)?)?);
        if end < start || end > data.len() {
            return None;
        }
        items.push((start, end));
    }
    Some((items, offset(count)?))
}

/// A Font DICT's `FontName` operator, 12 38 (Technical Note #5176, Table 10).
const OP_FONT_NAME: u16 = 0x0c26;

/// A CID-keyed Top DICT's `FDArray` operator, 12 36 (Technical Note #5176, Table 10).
const OP_FD_ARRAY: u16 = 0x0c24;

/// The string identifiers a Top DICT gives `FullName` and `FamilyName` (operators 2 and 3).
fn identity_strings(dict: &[u8]) -> Vec<usize> {
    let mut found = numbers_of(dict, 2);
    found.extend(numbers_of(dict, 3));
    found
}

/// The lone non-negative operand of each `operator` a DICT states: a string identifier or an
/// offset, by which operator it is.
fn numbers_of(dict: &[u8], operator: u16) -> Vec<usize> {
    operators(dict)
        .into_iter()
        .filter(|(stated, _)| *stated == operator)
        .filter_map(|(_, operands)| match operands.as_slice() {
            // not a repair: a negative operand is no string identifier or offset, so the
            // operator names nothing this rename could write over.
            [number] => usize::try_from(*number).ok(),
            _ => None,
        })
        .collect()
}

/// Each operator of a DICT with its operands, read by Technical Note #5176's DICT encoding:
/// operands before their operator, which is a byte of 0 to 21, or 12 and a second byte (stated
/// here as `0x0c00` and that byte). A DICT that stops reading stops the list there.
fn operators(dict: &[u8]) -> Vec<(u16, Vec<i64>)> {
    let mut found = Vec::new();
    let mut operands: Vec<i64> = Vec::new();
    let mut at = 0usize;
    while let Some(&first) = dict.get(at) {
        let (value, length) = match first {
            0..=21 => {
                let operator = if first == 12 {
                    let Some(&second) = dict.get(at.saturating_add(1)) else {
                        break;
                    };
                    0x0c00 | u16::from(second)
                } else {
                    u16::from(first)
                };
                found.push((operator, std::mem::take(&mut operands)));
                at = at.saturating_add(if first == 12 { 2 } else { 1 });
                continue;
            }
            28 => match (
                dict.get(at.saturating_add(1)),
                dict.get(at.saturating_add(2)),
            ) {
                (Some(&high), Some(&low)) => (i64::from(i16::from_be_bytes([high, low])), 3),
                _ => break,
            },
            29 => match dict.get(at.saturating_add(1)..at.saturating_add(5)) {
                Some(&[a, b, c, d]) => (i64::from(i32::from_be_bytes([a, b, c, d])), 5),
                _ => break,
            },
            30 => {
                // A real: nibbles to the one that is 0xf; its value names no string.
                let Some(end) = dict
                    .get(at.saturating_add(1)..)
                    .and_then(|rest| rest.iter().position(|b| b >> 4 == 0xf || b & 0xf == 0xf))
                else {
                    break;
                };
                (0, end.saturating_add(2))
            }
            // The operand encodings' arithmetic stays inside -1131..=1131; wrapping names no case.
            32..=246 => (i64::from(first).wrapping_sub(139), 1),
            247..=254 => {
                let Some(&second) = dict.get(at.saturating_add(1)) else {
                    break;
                };
                // 247 to 250 count up from 108 and 251 to 254 down from -108, 256 a step.
                // The arm's own range keeps each subtraction at 0 to 3.
                let step = if first < 251 {
                    first.wrapping_sub(247)
                } else {
                    first.wrapping_sub(251)
                };
                let magnitude = (i64::from(step) << 8)
                    .wrapping_add(i64::from(second))
                    .wrapping_add(108);
                let value = if first < 251 {
                    magnitude
                } else {
                    magnitude.wrapping_neg()
                };
                (value, 2)
            }
            _ => break,
        };
        operands.push(value);
        at = at.saturating_add(length);
    }
    found
}

/// The `name` table with each identity record `replacement` answers for given that answer as a
/// string of its own, appended to the storage; `replacement` is handed the record's platform,
/// encoding and name IDs and its bytes, and answers `None` to keep it. Shared storage is never
/// written over, so a legal notice sharing its bytes with an identity keeps them. `None` where the
/// table is malformed.
fn name_table(
    program: &[u8],
    mut replacement: impl FnMut((u16, u16, u16), &[u8]) -> Option<Vec<u8>>,
) -> Option<Names> {
    let tables = sfnt::sfnt_tables(program)?;
    let Some(&(start, length)) = tables.get(b"name".as_slice()) else {
        return Some(Names::Unchanged);
    };
    let source = program.get(start..start.checked_add(length)?)?;
    if word(source, 0)? > 1 {
        return None;
    }
    let count = usize::from(word(source, 2)?);
    let storage = usize::from(word(source, 4)?);
    let records_end = 6usize.checked_add(count.checked_mul(12)?)?;
    if storage < records_end || storage > source.len() {
        return None;
    }
    let mut out = source.to_vec();
    let mut changed = false;
    for index in 0..count {
        let at = 6usize.checked_add(index.checked_mul(12)?)?;
        let id = word(source, at.checked_add(6)?)?;
        // OpenType name IDs: family/subfamily, unique/full/PostScript, typographic, compatible
        // full, CID findfont, WWS and variation PostScript prefix. Never copyright or licence.
        if !matches!(id, 1..=4 | 6 | 16..=18 | 20..=22 | 25) {
            continue;
        }
        let length = usize::from(word(source, at.checked_add(8)?)?);
        let offset = usize::from(word(source, at.checked_add(10)?)?);
        let begin = storage.checked_add(offset)?;
        let bytes = source.get(begin..begin.checked_add(length)?)?;
        let platform = word(source, at)?;
        let encoding = word(source, at.checked_add(2)?)?;
        let Some(replacement) = replacement((platform, encoding, id), bytes) else {
            continue;
        };
        // not a repair: this program's own rewrite of a table it already read; a string offset or
        // length past 16 bits declines the rename, as the callers' contract says.
        let offset = u16::try_from(out.len().checked_sub(storage)?).ok()?;
        let stated = u16::try_from(replacement.len()).ok()?;
        out.get_mut(at.checked_add(8)?..at.checked_add(10)?)?
            .copy_from_slice(&stated.to_be_bytes());
        out.get_mut(at.checked_add(10)?..at.checked_add(12)?)?
            .copy_from_slice(&offset.to_be_bytes());
        out.extend_from_slice(&replacement);
        changed = true;
    }
    Some(if changed {
        Names::Rewritten(out)
    } else {
        Names::Unchanged
    })
}

/// What [`name_table`] made of a program's `name` table.
enum Names {
    /// The program has none, or no record was asked to change.
    Unchanged,
    /// The table as it is to be written.
    Rewritten(Vec<u8>),
}

/// A checked big-endian field in the name table.
fn word(bytes: &[u8], at: usize) -> Option<u16> {
    // not a repair: a two-byte slice always converts to two bytes; the `get` is the bound.
    Some(u16::from_be_bytes(
        bytes.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

/// Equal-length tokens preserve each record's encoding and length.
fn replace(bytes: &mut [u8], old: &[u8], new: &[u8]) {
    let mut cursor = 0;
    while let Some(tail) = bytes.get_mut(cursor..) {
        let Some(relative) = tail.windows(old.len()).position(|part| part == old) else {
            break;
        };
        let Some(part) = tail.get_mut(relative..relative.saturating_add(old.len())) else {
            break;
        };
        part.copy_from_slice(new);
        cursor = cursor.saturating_add(relative).saturating_add(old.len());
    }
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "fixed font fixtures and checked table records"
    )]

    use super::{liberation, own, word};
    use crate::substitute::{Family, Request};

    /// The active records, not orphaned string storage a table replacement may leave behind.
    fn records(program: &[u8]) -> Vec<(u16, Vec<u8>)> {
        records_on(program)
            .into_iter()
            .map(|(_, id, bytes)| (id, bytes))
            .collect()
    }

    /// [`records`] with each record's platform ID.
    fn records_on(program: &[u8]) -> Vec<(u16, u16, Vec<u8>)> {
        let tables = crate::sfnt::sfnt_tables(program).expect("sfnt");
        let (start, length) = tables[b"name".as_slice()];
        let names = &program[start..start + length];
        let storage = usize::from(word(names, 4).expect("storage"));
        (0..usize::from(word(names, 2).expect("count")))
            .map(|index| {
                let at = 6 + index * 12;
                let id = word(names, at + 6).expect("id");
                let length = usize::from(word(names, at + 8).expect("length"));
                let offset = storage + usize::from(word(names, at + 10).expect("offset"));
                let platform = word(names, at).expect("platform");
                (platform, id, names[offset..offset + length].to_vec())
            })
            .collect()
    }

    #[test]
    fn every_liberation_style_loses_only_its_reserved_identity_and_keeps_its_glyph_tables() {
        // A550 and OFL condition 3 reserve Liberation in Modified Versions. OpenType's name
        // table supplies every platform/language identity; copyright and licence are not names.
        for bold in [false, true] {
            for italic in [false, true] {
                let (before, _) = crate::standard::face(Request {
                    family: Family::SansSerif,
                    bold,
                    italic,
                    standard: true,
                });
                let after = liberation(before).expect("rename");
                let old = records(before);
                let new = records(&after);
                assert_ne!(old, new);
                for ((id, old), (new_id, new)) in old.iter().zip(&new) {
                    assert_eq!(id, new_id);
                    if matches!(id, 0 | 7..=15) {
                        assert_eq!(old, new, "legal and attribution record {id}");
                    } else {
                        assert!(!new.windows(10).any(|part| part == b"Liberation"));
                        let utf16: Vec<u8> = "Liberation"
                            .encode_utf16()
                            .flat_map(u16::to_be_bytes)
                            .collect();
                        assert!(!new.windows(utf16.len()).any(|part| part == utf16));
                    }
                }
                let old_tables = crate::sfnt::sfnt_tables(before).expect("old");
                let new_tables = crate::sfnt::sfnt_tables(&after).expect("new");
                for (tag, &(at, length)) in &old_tables {
                    if tag == b"name" || tag == b"head" {
                        continue;
                    }
                    let (new_at, new_length) = new_tables[tag];
                    assert_eq!(length, new_length);
                    assert_eq!(
                        &before[at..at + length],
                        &after[new_at..new_at + new_length],
                        "table {tag:?}"
                    );
                }
                let sum = after.chunks(4).fold(0u32, |sum, bytes| {
                    let mut word = [0; 4];
                    word[..bytes.len()].copy_from_slice(bytes);
                    sum.wrapping_add(u32::from_be_bytes(word))
                });
                assert_eq!(sum, 0xb1b0_afba, "OpenType head checkSumAdjustment");
                assert_eq!(liberation(&after).expect("already renamed"), after);
            }
        }
    }

    #[test]
    fn a_face_whose_reserved_names_are_unread_keeps_no_identity_and_keeps_its_style_and_notices() {
        // ADR 5493: every identity record states this program's name, in its record's own
        // encoding; the subfamily names a style and stays, and so does every legal record.
        let (before, _) = crate::standard::face(Request {
            family: Family::SansSerif,
            bold: true,
            italic: false,
            standard: true,
        });
        let after = own(before).expect("rename");
        let utf16: Vec<u8> = "QuorraText"
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect();
        let old = records_on(before);
        let new = records_on(&after);
        assert_eq!(old.len(), new.len());
        let mut renamed = 0;
        for ((platform, id, old), (_, new_id, new)) in old.iter().zip(&new) {
            assert_eq!(id, new_id);
            if matches!(id, 1 | 3 | 4 | 6 | 16 | 18 | 20 | 21 | 25) {
                let expected: &[u8] = if *platform == 1 {
                    b"QuorraText"
                } else {
                    &utf16
                };
                assert_eq!(new, expected, "identity record {id} on platform {platform}");
                renamed += 1;
            } else {
                assert_eq!(old, new, "style or legal record {id}");
            }
        }
        assert!(
            renamed >= 4,
            "the family, unique, full and PostScript names"
        );
        let old_tables = crate::sfnt::sfnt_tables(before).expect("old");
        let new_tables = crate::sfnt::sfnt_tables(&after).expect("new");
        for (tag, &(at, length)) in &old_tables {
            if tag == b"name" || tag == b"head" {
                continue;
            }
            let (new_at, new_length) = new_tables[tag];
            assert_eq!(
                &before[at..at + length],
                &after[new_at..new_at + new_length],
                "table {tag:?}"
            );
        }
        assert_eq!(own(&after).expect("already its own"), after);
    }

    #[test]
    fn an_opentype_cff_face_loses_its_name_in_its_cff_table_too() {
        // ADR 5493: the Name INDEX and the Top DICT's FullName and FamilyName name the face as
        // its `name` table does; each is written over at its own length, so no offset moves.
        let before: &[u8] =
            include_bytes!("../../pdf-model/tests/fixtures/opentype-selection/cff.otf");
        let after = own(before).expect("rename");
        let table = |program: &[u8]| {
            let tables = crate::sfnt::sfnt_tables(program).expect("sfnt");
            let (at, length) = tables[b"CFF ".as_slice()];
            program[at..at + length].to_vec()
        };
        let (old, cff) = (table(before), table(&after));
        assert_eq!(old.len(), cff.len());
        let (names, after_names) = super::cff_index(&cff, usize::from(cff[2])).expect("names");
        let (tops, after_tops) = super::cff_index(&cff, after_names).expect("top dicts");
        let (strings, _) = super::cff_index(&cff, after_tops).expect("strings");
        assert_eq!(
            &cff[names[0].0..names[0].1],
            b"QuorraTe",
            "AuditCFF's eight bytes"
        );
        let identities = super::identity_strings(&cff[tops[0].0..tops[0].1]);
        assert_eq!(identities.len(), 2, "FullName and FamilyName");
        for sid in identities {
            let (start, end) = strings[sid - 391];
            assert_eq!(&cff[start..end], b"QuorraTe");
        }
        let differ: Vec<usize> = (0..cff.len()).filter(|&at| cff[at] != old[at]).collect();
        assert!(
            differ.len() <= 3 * 8,
            "only the three names' bytes: {differ:?}"
        );
        for (id, record) in records(&after) {
            if matches!(id, 1 | 4 | 6) {
                assert!(!record.windows(8).any(|part| part == b"AuditCFF"));
            }
        }
        assert_eq!(
            crate::cff::glyph_count(&cff).expect("the table reads"),
            crate::cff::glyph_count(&old).expect("the table read")
        );
    }

    #[test]
    fn a_bare_cid_keyed_subset_loses_its_name_in_its_font_dicts_too() {
        // ADR 5517: the archive's CID-keyed subset of a machine's `CFF ` face states the face in
        // its Name INDEX (§9.9.2's tag and the PostScript name) and in its Font DICT's FontName.
        let face: &[u8] =
            include_bytes!("../../pdf-model/tests/fixtures/opentype-selection/cff.otf");
        let by_cid: std::collections::BTreeMap<u16, u16> = [(1, 3), (2, 4)].into_iter().collect();
        let subset = crate::embed::renumbered(face, crate::substitute::Format::Sfnt, &by_cid)
            .expect("a subset");
        let stated = |program: &[u8]| program.windows(8).any(|part| part == b"AuditCFF");
        assert!(stated(&subset.program), "the subset names its face");
        let (after, name) = super::own_subset(
            &subset.program,
            crate::substitute::Format::BareCff,
            &subset.name,
        )
        .expect("rename");
        assert!(!stated(&after), "no string of the table names the face");
        assert_eq!(name.len(), subset.name.len());
        assert_eq!(
            name.get(..7),
            subset.name.get(..7),
            "§9.9.2's tag names the subset and stays"
        );
        assert!(
            name.get(7..)
                .is_some_and(|rest| rest.starts_with("QuorraTe"))
        );
        let (names, _) = super::cff_index(&after, usize::from(after[2])).expect("names");
        assert_eq!(
            &after[names[0].0..names[0].1],
            name.as_bytes(),
            "Table 117: the dictionaries state the program's CIDFontName"
        );
        assert_eq!(after.len(), subset.program.len(), "no offset moves");
        assert_eq!(
            crate::cff::glyph_count(&after).expect("the table reads"),
            crate::cff::glyph_count(&subset.program).expect("the table read")
        );
        assert_eq!(
            super::own_as(&after, crate::substitute::Format::BareCff).expect("again"),
            after
        );
    }

    #[test]
    fn malformed_name_storage_is_refused_before_mutation() {
        let (program, _) = crate::standard::face(Request {
            family: Family::SansSerif,
            bold: false,
            italic: false,
            standard: true,
        });
        let tables = crate::sfnt::sfnt_tables(program).expect("sfnt");
        let (start, _) = tables[b"name".as_slice()];
        let mut bad = program.to_vec();
        bad[start + 4..start + 6].copy_from_slice(&0u16.to_be_bytes());
        assert!(liberation(&bad).is_none());
    }
    #[test]
    fn shared_legal_storage_survives_and_bad_identity_offsets_refuse() {
        let (program, _) = crate::standard::face(Request {
            family: Family::SansSerif,
            bold: false,
            italic: false,
            standard: true,
        });
        // Two records deliberately share the exact bytes: copyright and family identity.
        let mut names = vec![0, 0, 0, 2, 0, 30];
        for id in [0u16, 1] {
            for value in [1u16, 0, 0, id, 10, 0] {
                names.extend_from_slice(&value.to_be_bytes());
            }
        }
        names.extend_from_slice(b"Liberation");
        let source = crate::sfnt::with_name_table(program, names.clone()).expect("fixture");
        let renamed = liberation(&source).expect("rename shared storage");
        assert_eq!(
            records(&renamed),
            vec![(0, b"Liberation".to_vec()), (1, b"QuorraText".to_vec())]
        );
        names[28..30].copy_from_slice(&u16::MAX.to_be_bytes());
        let malformed = crate::sfnt::with_name_table(program, names).expect("malformed fixture");
        assert!(liberation(&malformed).is_none());
    }
}
