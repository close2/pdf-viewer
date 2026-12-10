//! One object named many times is held once: review 2498's shape R04 at the sites its audits found
//! in this crate, each run alone in a child under the C8 harness's counting allocator (ADRs 4325,
//! 4413 and 4414).
//!
//! ISO 32000-2 §7.3.10: an indirect object has "a unique object identifier by which other objects
//! can refer to it", so one object may be named by as many references as a file writes. Each case
//! is a file that names one large value from many places, and each failed while `Document::get`
//! answered with a deep copy: the copies outgrew the memory bound or the copying outran the
//! processor bound. A shared answer is a reference count, so each now holds the value once.

use std::time::Duration;

use pdf_model::outline::Outline;
use pdf_model::page::Pages;
use pdf_model::structure::Tree;
use pdf_syntax::{Document, ObjectId};

use crate::counting_allocator;
use crate::hostile_shapes::{self, Bounds};

/// Ten seconds of processor time and 256 MiB live at once: each case below holds its value once
/// in at most about 50 MiB, and once per reference in tens of gibibytes.
fn bounds() -> Bounds {
    Bounds::new(Duration::from_secs(10), 256 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    )
}

/// `count` space-separated copies of `item`.
fn repeated(item: &str, count: usize) -> String {
    vec![item; count].join(" ")
}

/// 2497-D04, its copy half: a page found by scanning climbs `/Parent` to inherit, and each step
/// held a copy of the parent with its `/Annots`. The page names itself, and its `/Annots` holds
/// 2^20 entries, so a copy per step was 2^20 objects a step. The climb's bound is R01's; what is
/// asked here is that a step costs a handle (§7.7.3.4's inheritance reads one dictionary per
/// ancestor, and the ancestor is one object).
#[test]
fn a_self_parented_pages_annotations_are_held_once_on_the_climb() {
    let objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec(),
        format!(
            "<< /Type /Page /Parent 3 0 R /MediaBox [0 0 1 1] /Annots [{}] >>",
            repeated("null", 1 << 20)
        )
        .into_bytes(),
    ];
    let bytes = hostile_shapes::file(&objects, 1, "");
    let outcome = hostile_shapes::in_a_child(bounds(), move || {
        let document = Document::open(bytes).expect("the table is exact, so the file opens");
        let _ = Pages::new(&document).get(0);
    });
    println!("D04: peak {:?} bytes", outcome.peak);
    outcome.assert_within_bounds();
}

/// 2497-D04, its climb half: the self-parented page's climb stops at the first `/Parent` it has
/// already passed through, which §7.7.3.2's tree cannot state, and logs it as the cycle it is —
/// not as a climb cut short by this reader's depth bound (ADR 5881).
#[test]
fn a_self_parented_pages_climb_stops_at_the_cycle() {
    let objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec(),
        b"<< /Type /Page /Parent 3 0 R /MediaBox [0 0 1 1] >>".to_vec(),
    ];
    let document = Document::open(hostile_shapes::file(&objects, 1, ""))
        .expect("the table is exact, so the file opens");
    let page = Pages::new(&document).get(0);
    assert!(page.is_some(), "the scanned page is found");
    let logged: Vec<&str> = document
        .repairs()
        .iter()
        .map(|repair| repair.class.name)
        .collect();
    assert!(
        logged.contains(&"model/page-tree-cycle"),
        "the cycle is logged: {logged:?}"
    );
    assert!(
        !logged.contains(&"model/page-tree-past-a-bound"),
        "the climb did not run to the depth bound: {logged:?}"
    );
}

/// 2497-D08: §14.8.4.2's role map walked for every element, each of its 61 steps resolving an
/// indirect `/RoleMap` of 2^16 entries, the most a dictionary may hold here. Every step copied the map, so 4096 elements cost about
/// 2^18 copies of it; a shared map makes each step a lookup.
#[test]
fn a_role_map_named_at_every_step_is_read_in_place() {
    const ELEMENTS: usize = 4096;
    let chain = (0..60)
        .map(|step| format!("/R{step} /R{} ", step + 1))
        .collect::<Vec<_>>()
        .concat();
    // The map fills `max_dict_len`, the parser's own bound on a dictionary's entries.
    let filler = (0..(1 << 16) - 61)
        .map(|key| format!("/F{key} /P "))
        .collect::<Vec<_>>()
        .concat();
    let kids = (0..ELEMENTS)
        .map(|index| format!("{} 0 R", 6 + index))
        .collect::<Vec<_>>()
        .join(" ");
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R /StructTreeRoot 3 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec(),
        b"<< /Type /StructTreeRoot /K 5 0 R /RoleMap 4 0 R >>".to_vec(),
        format!("<< {chain}/R60 /P {filler}>>").into_bytes(),
        format!("<< /Type /StructElem /S /Document /P 3 0 R /K [{kids}] >>").into_bytes(),
    ];
    objects.extend((0..ELEMENTS).map(|_| b"<< /Type /StructElem /S /R0 /P 5 0 R >>".to_vec()));
    let bytes = hostile_shapes::file(&objects, 1, "");
    let outcome = hostile_shapes::in_a_child(bounds(), move || {
        let document = Document::open(bytes).expect("the table is exact, so the file opens");
        let tree = Tree::of(&document).expect("the catalog names a structure tree root");
        for index in 0..ELEMENTS {
            let id = ObjectId::new(u32::try_from(6 + index).expect("small"), 0);
            let element = document.get(id);
            let element = element.as_dict().expect("each element is a dictionary");
            let role = tree.mapped_role(&document, element);
            assert_eq!(
                role.name, "P",
                "R0 maps through 61 steps to a standard type"
            );
        }
    });
    println!("D08: peak {:?} bytes", outcome.peak);
    outcome.assert_within_bounds();
}

/// 2497-D11, its copy half: an outline whose items each name a destination in the catalog's
/// `/Dests` (§12.3.2.4), asked which section a page is in. Every item's lookup copied the whole
/// `/Dests` dictionary, so 2^14 items over a `/Dests` of 2^14 entries copied 2^28 entries a
/// question; a shared dictionary makes each lookup a search.
#[test]
fn a_dests_dictionary_named_by_every_outline_item_is_read_in_place() {
    const ITEMS: usize = 1 << 14;
    let dests = (0..ITEMS)
        .map(|key| format!("/D{key} [4 0 R /Fit] "))
        .collect::<Vec<_>>()
        .concat();
    let first = 7;
    let items: Vec<Vec<u8>> = (0..ITEMS)
        .map(|index| {
            let number = first + index;
            let previous = if index == 0 {
                String::new()
            } else {
                format!("/Prev {} 0 R ", number - 1)
            };
            let next = if index + 1 == ITEMS {
                String::new()
            } else {
                format!("/Next {} 0 R ", number + 1)
            };
            format!("<< /Title (s{index}) /Parent 6 0 R /Dest /D{index} {previous}{next}>>")
                .into_bytes()
        })
        .collect();
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R /Dests 5 0 R /Outlines 6 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_vec(),
        b"<< >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1 1] /Resources 3 0 R >>".to_vec(),
        format!("<< {dests}>>").into_bytes(),
        format!(
            "<< /Type /Outlines /First {first} 0 R /Last {} 0 R /Count {ITEMS} >>",
            first + ITEMS - 1
        )
        .into_bytes(),
    ];
    objects.extend(items);
    let bytes = hostile_shapes::file(&objects, 1, "");
    let outcome = hostile_shapes::in_a_child(bounds(), move || {
        let document = Document::open(bytes).expect("the table is exact, so the file opens");
        let pages = Pages::new(&document);
        let outline = Outline::read(&document, &pages);
        let indices = pages.indices();
        assert!(
            outline.section_at_with(&document, &indices, 0).is_some(),
            "every item names page one"
        );
    });
    println!("D11: peak {:?} bytes", outcome.peak);
    outcome.assert_within_bounds();
}
