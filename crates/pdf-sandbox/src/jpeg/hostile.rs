//! Hand-built hostile codestreams against the `DCTDecode` glue's own walks (review 2313 G8,
//! ADR 3952): each is the smallest ITU-T T.81 codestream that reaches one bound, built here from
//! the marker segments T.81 Annex B defines, so that what each test expects follows from the
//! codestream's own statements.

use super::FirstScan;

/// `SOI`, a `DQT` of ones, a baseline `SOF0` of one component at `width` x `lines`, an optional
/// `DRI`, a `DC` and an `AC` table that each map the one-bit code `0` to symbol 0, and an `SOS`:
/// the header of a frame whose every block is the all-zero code twice (T.81 Annex B, F.1.2).
fn header(width: u16, lines: u16, restart: Option<u16>) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8];
    out.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    out.extend_from_slice(&[1; 64]);
    out.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
    out.extend_from_slice(&lines.to_be_bytes());
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
    for class in [0x00, 0x10] {
        out.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x14, class, 1]);
        out.extend_from_slice(&[0; 15]);
        out.push(0);
    }
    if let Some(interval) = restart {
        out.extend_from_slice(&[0xFF, 0xDD, 0x00, 0x04]);
        out.extend_from_slice(&interval.to_be_bytes());
    }
    out.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00]);
    out
}

/// `header` followed by `entropy` and `EOI`.
fn codestream(width: u16, lines: u16, restart: Option<u16>, entropy: &[u8]) -> Vec<u8> {
    let mut out = header(width, lines, restart);
    out.extend_from_slice(entropy);
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
}

/// How many markers the walk recorded inside the scan.
fn recorded(scan: &FirstScan) -> usize {
    scan.restarts.len()
}

/// **2313 S02: a stuffed byte costs the walk nothing.** An 8 x 8 frame whose scan is four million
/// stuffed `FF 00` pairs: T.81 F.1.2.3's stuffing is a byte of data, and neither reader of the
/// walk needs its position (the cut removes it as it copies), so the walk records none of them.
///
/// Calibrated per trap 13: with every stuffed pair recorded, the count is four million, 24 bytes
/// each — twelve times the input.
#[test]
fn a_scan_of_stuffed_bytes_records_no_marker() {
    let data = codestream(8, 8, None, &[0xFF, 0x00].repeat(4_000_000));
    let scan = super::first_scan(&data).expect("the codestream has a scan");
    assert_eq!(recorded(&scan), 0);
    assert_eq!(scan.ends.map(|marker| marker.code), Some(0xD9));
}

/// **2313 S02's second half: restart markers are recorded only as far as the frame has room for
/// intervals.** An 8 x 8 frame is one MCU, so it holds one restart interval and at most the one
/// marker that ends it (T.81 B.2.4.4: an interval is `Ri` MCUs, at least one); a million markers
/// in its scan are recorded up to that room and no further, and the intervals are then declined,
/// so the frame is decoded whole.
///
/// Calibrated per trap 13: with every marker recorded, the count is a million.
#[test]
fn restart_markers_past_the_frames_intervals_are_not_recorded() {
    let entropy: Vec<u8> = (0..1_000_000u32)
        .zip((0xD0..=0xD7u8).cycle())
        .flat_map(|(_, code)| [0xFF, code])
        .collect();
    let data = codestream(8, 8, Some(1), &entropy);
    let scan = super::first_scan(&data).expect("the codestream has a scan");
    assert_eq!(recorded(&scan), 1);
    assert!(scan.restarts_overflow);
}

/// **2387 Y05: the room is the grid the decode admits, not the grid the header states.** A
/// 65535 x 65535 frame states 8192 x 8192 MCUs, room for 67 million markers at 24 bytes each,
/// and is past [`super::MAX_PIXELS`], which refuses it before a marker is read. The walk records
/// none of the markers in its scan and says they overflowed, so the frame is offered whole and
/// refused there.
///
/// Calibrated per trap 13: with the room the header's MCU count, every marker is recorded.
#[test]
fn restart_markers_of_a_frame_past_the_pixel_bound_are_not_recorded() {
    let entropy: Vec<u8> = (0..100_000u32)
        .zip((0xD0..=0xD7u8).cycle())
        .flat_map(|(_, code)| [0xFF, code])
        .collect();
    let data = codestream(65535, 65535, Some(1), &entropy);
    let scan = super::first_scan(&data).expect("the codestream has a scan");
    assert_eq!(recorded(&scan), 0);
    assert!(scan.restarts_overflow);
}

/// The room's edge is [`super::MAX_PIXELS`] itself: a 16384 x 16384 frame is exactly the bound
/// and keeps one marker for each of its 2048 x 2048 MCUs (T.81 A.2, B.2.4.4); one line more is
/// past it and has room for none.
#[test]
fn the_restart_room_ends_at_the_pixel_bound() {
    let room = |width: u16, lines: u16| {
        let data = header(width, lines, Some(1));
        let scan = super::first_scan(&data).expect("the codestream has a scan");
        super::restart_room(&data, scan.y_at)
    };
    assert_eq!(16_384 * 16_384, super::MAX_PIXELS);
    assert_eq!(room(16_384, 16_384), 2048 * 2048);
    assert_eq!(room(16_384, 16_385), 0);
    assert_eq!(room(8, 8), 1);
}

/// **2313 S06 does not reproduce, and this is its input.** A codestream with two `SOF0` segments,
/// 1 x 1 then 65535 x 65535, a `DRI` and an `SOS`: the band layout reads the second frame header,
/// but `zune-jpeg` refuses a second start-of-frame marker at its header ("Two Start of Frame
/// Markers"), and both public routes ask its header first — `decode` answers its error,
/// and `banded_decodes` offers no band — so the two readings never disagree on a decode.
#[test]
fn two_frame_headers_offer_no_band_and_no_decode() {
    let mut data = vec![0xFF, 0xD8];
    data.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    data.extend_from_slice(&[1; 64]);
    for (lines, width) in [(1u16, 1u16), (65535, 65535)] {
        data.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
        data.extend_from_slice(&lines.to_be_bytes());
        data.extend_from_slice(&width.to_be_bytes());
        data.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
    }
    let tail = codestream(8, 8, Some(1), &[0x00; 16]);
    let after_sof = tail
        .windows(2)
        .position(|pair| pair == [0xFF, 0xC4])
        .expect("the tables follow the frame header");
    data.extend_from_slice(tail.get(after_sof..).expect("the rest of the codestream"));

    let decodes = super::banded_decodes(&data, 8);
    assert!(decodes.whole.is_none() && decodes.at_restarts.is_none() && decodes.at_rows.is_none());
    assert!(
        super::decode(
            &data,
            None,
            super::Bands::AtRestartsOrRows,
            super::MAX_PIXELS * 4
        )
        .is_err()
    );
}

/// **2313 S07: the cut's pass stops where its data does.** A 64 x 16 384-line frame of 16 384
/// blocks, two bits each, given 100 bytes of entropy-coded data: the reader loads zeros past the
/// end, and every zero is the all-zero code, so a pass that ran on would decode the whole frame
/// from them before refusing it at its end. It stops at the first MCU row that ends past the
/// data, within one row's bits of it.
///
/// Calibrated per trap 13: without the stop the reader ends at the frame's 32 768 bits.
#[test]
fn the_cut_pass_stops_at_the_end_of_its_data() {
    let data = codestream(64, 16_384, None, &[0x00; 100]);
    let scan = super::first_scan(&data).expect("the codestream has a scan");
    let frame = super::cut::read(&data, &scan).expect("the cut admits a baseline frame");
    let mut bits = super::cut::Bits::at(&frame.entropy, 0);
    assert!(super::cut::pass(&frame, &mut bits).is_none());
    let carried = 100 * 8;
    let one_row = 8 * 2;
    assert!(
        bits.position() <= carried + one_row + 64,
        "the pass read to bit {}",
        bits.position()
    );
}
