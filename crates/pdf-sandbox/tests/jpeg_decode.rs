//! `DCTDecode` asked of the confined worker: the frame it answers is the frame this process decodes
//! in place, a frame the ordinary worker cannot hold reaches a worker sized for it, and a refused
//! codestream is a sentence rather than a lost worker (`doc/questions/A1129`, option 2; ADR 4283).
//!
//! What a frame's samples *are* — Table 13's ranking, the four components left four, the `DNL` —
//! is `pdf-model`'s DCT tests' subject, and they now reach the worker through `pdf_sandbox::decode`.
//! This file holds the crossing: that the confined route and the in-place route give one answer.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "test code over frames of a few thousand pixels a side; a test's panic fails as \
              loudly as an assertion and names the line"
)]

use pdf_sandbox::{Decoded, Jpeg, JpegOutput, Request, Sandbox, SandboxError};

/// `pdf-model`'s band fixtures: frames with restart intervals at every MCU row, and without.
const FIXTURES: [(&str, &[u8]); 7] = [
    (
        "hv_row",
        include_bytes!("../../pdf-model/tests/restart/hv_row.jpg"),
    ),
    (
        "grey_row",
        include_bytes!("../../pdf-model/tests/restart/grey_row.jpg"),
    ),
    (
        "hv_across",
        include_bytes!("../../pdf-model/tests/restart/hv_across.jpg"),
    ),
    (
        "hv_truncated",
        include_bytes!("../../pdf-model/tests/restart/hv_truncated.jpg"),
    ),
    ("cut_hv", include_bytes!("../../pdf-model/tests/cut/hv.jpg")),
    (
        "cut_grey",
        include_bytes!("../../pdf-model/tests/cut/grey.jpg"),
    ),
    (
        "cut_optimised",
        include_bytes!("../../pdf-model/tests/cut/hv_optimised.jpg"),
    ),
];

fn request(data: &[u8], output: JpegOutput, alone: bool) -> Request<'_> {
    Request::Jpeg {
        data,
        colour_transform: None,
        output,
        alone,
    }
}

fn frame(answer: Result<Decoded, SandboxError>) -> Result<Jpeg, SandboxError> {
    answer.map(|decoded| match decoded {
        Decoded::Jpeg(jpeg) => jpeg,
        other => panic!("a JPEG request was answered with {other:?}"),
    })
}

/// **The worker's frame is the frame decoded in place**, whole there and in bands here, for every
/// fixture and for both of a process's band plans: the confinement moved where the codec runs and
/// nothing about what it answers.
#[test]
fn the_confined_worker_answers_the_frame_this_process_decodes_in_place() {
    for (name, data) in FIXTURES {
        for alone in [false, true] {
            let confined =
                frame(Sandbox::shared().decode(&request(data, JpegOutput::Raster, alone)))
                    .unwrap_or_else(|error| panic!("{name}: the worker refused: {error}"));
            let here = frame(pdf_sandbox::decode_here(&request(
                data,
                JpegOutput::Raster,
                alone,
            )))
            .unwrap_or_else(|error| panic!("{name}: refused in place: {error}"));
            assert_eq!(confined.grid, here.grid, "{name}");
            assert_eq!(confined.components, here.components, "{name}");
            assert_eq!(confined.stated_components, here.stated_components, "{name}");
            assert!(confined.samples == here.samples, "{name}: the same samples");
        }
    }
}

/// **A worker's kept mapping answers a frame of the length it was kept at, and a frame of another
/// length is sent a region of its own**: one worker of its own answers frames of two sizes in the
/// order first, first, second, first, first, so the kept region is sent, named, replaced, sent again
/// and named (ADR 4675), and every answer is the frame decoded in place.
#[test]
fn a_held_region_answers_each_frame_as_in_place() {
    let sandbox = Sandbox::with_timeout(std::time::Duration::from_secs(30));
    let larger = flat_frame(96, 64);
    let (first, second) = (FIXTURES[0], ("flat 96 x 64", larger.as_slice()));
    let grid = |data| {
        frame(pdf_sandbox::decode_here(&request(
            data,
            JpegOutput::Raster,
            true,
        )))
        .map(|here| here.grid)
        .unwrap()
    };
    assert_ne!(grid(first.1), grid(second.1), "two frames of two sizes");
    for (name, data) in [first, first, second, first, first] {
        let confined = frame(sandbox.decode(&request(data, JpegOutput::Raster, true)))
            .unwrap_or_else(|error| panic!("{name}: the worker refused: {error}"));
        let here = frame(pdf_sandbox::decode_here(&request(
            data,
            JpegOutput::Raster,
            true,
        )))
        .unwrap_or_else(|error| panic!("{name}: refused in place: {error}"));
        assert_eq!(confined.grid, here.grid, "{name}");
        assert!(confined.samples == here.samples, "{name}: the same samples");
    }
}

/// A grey frame's luminance plane crosses as one byte a pixel, and a colour frame's is refused,
/// which `pdf-model`'s soft mask reads as "take the raster".
#[test]
fn a_luminance_plane_crosses_and_a_colour_frame_has_none() {
    let grey = FIXTURES[1].1;
    let plane =
        frame(Sandbox::shared().decode(&request(grey, JpegOutput::Luminance, false))).unwrap();
    let raster =
        frame(Sandbox::shared().decode(&request(grey, JpegOutput::Raster, false))).unwrap();
    assert_eq!(plane.components, 1);
    assert_eq!(plane.grid, raster.grid);
    let first_channel: Vec<u8> = raster.samples.iter().step_by(4).copied().collect();
    assert!(plane.samples == first_channel, "the raster's first channel");

    let colour = FIXTURES[0].1;
    let refused = frame(Sandbox::shared().decode(&request(colour, JpegOutput::Luminance, false)));
    assert!(
        matches!(&refused, Err(SandboxError::Undecodable { .. })),
        "{refused:?}"
    );
}

/// **A codestream the decoder refuses is a sentence, and the worker answers the next one.** The
/// hostile-input bounds of `pdf_sandbox::jpeg`'s own tests now act in the worker; what this holds
/// is that their refusal crosses as the decoder's words and costs no worker.
#[test]
fn a_refused_codestream_is_a_sentence_and_the_worker_lives() {
    let colour = FIXTURES[0].1;
    for broken in [&b"\xFF\xD8\xFF\xD9"[..], &colour[..40], b"not a JPEG"] {
        let refused = frame(Sandbox::shared().decode(&request(broken, JpegOutput::Raster, true)));
        let Err(SandboxError::Undecodable { detail }) = &refused else {
            panic!(
                "refused as the decoder's sentence: {:?}",
                refused.map(|jpeg| jpeg.grid)
            );
        };
        assert!(detail.starts_with("JPEG"), "{detail}");
        assert!(
            frame(Sandbox::shared().decode(&request(colour, JpegOutput::Raster, true))).is_ok(),
            "the worker answers after a refusal"
        );
    }
}

/// `SOI`, one-bit `DC` and `AC` codes for symbol 0, a baseline frame of one component at `width` x
/// `lines`, and a scan in which every block is those two codes: a grey frame of any size from a
/// few bytes a block (ITU-T T.81 Annex B, F.1.2).
fn flat_frame(width: u16, lines: u16) -> Vec<u8> {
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
    out.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00]);
    let blocks = usize::from(width).div_ceil(8) * usize::from(lines).div_ceil(8);
    out.resize(out.len() + (blocks * 2).div_ceil(8), 0);
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
}

/// **A frame past the ordinary worker's ceiling reaches a worker sized for it.** 4200 x 4100 is
/// 17.2 M pixels, 68.9 M samples at four a pixel, past the 2^26 the ordinary worker was measured
/// for: that worker refuses it in a sentence, and `pdf_sandbox::decode` routes it to a larger one
/// and answers. Calibrated by the refusal (trap 13): without the routing the answer is that
/// sentence.
#[test]
fn a_frame_past_the_ordinary_ceiling_reaches_a_worker_sized_for_it() {
    let data = flat_frame(4200, 4100);
    let ordinary = frame(Sandbox::shared().decode(&request(&data, JpegOutput::Raster, true)));
    assert!(
        matches!(&ordinary, Err(SandboxError::Undecodable { detail }) if detail.contains("sized for")),
        "{ordinary:?}"
    );
    let routed = frame(pdf_sandbox::decode(&request(
        &data,
        JpegOutput::Raster,
        true,
    )))
    .unwrap();
    assert_eq!(routed.grid, (4200, 4100));
    assert_eq!(routed.samples.len(), 4200 * 4100 * 4);
}
