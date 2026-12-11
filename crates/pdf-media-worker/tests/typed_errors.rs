//! The media worker's decoders refuse with a typed error whose variant says what kind of refusal it
//! is and whose `Display` is the sentence the refusal has always said (audit finding 2315-E12,
//! ADR 6447). Each test names the exact variant and value, so that a refusal moved to another kind,
//! or a sentence reworded, fails here.

use pdf_media_worker::aac::{AacError, Session};
use pdf_media_worker::mp4::{self, Mp4Error, OBJECT_TYPE_MPEG4_AUDIO};
use pdf_media_worker::sound::{self, Encoding, SoundError, SoundFormat};
use pdf_media_worker::wave::{self, WaveError};
use pdf_media_worker::wire::{self, WireError};

/// A box request cut short in the middle of its length is a truncation, and the literal says which
/// field.
#[test]
fn a_box_request_cut_short_is_truncated() {
    assert_eq!(
        wire::decode_box_request(&[wire::VERSION, 1, 2, 3]),
        Err(WireError::Truncated(
            "a box request cut short before its length"
        ))
    );
}

/// A message of a version this side does not read is a version refusal, with the sentence naming
/// both versions.
#[test]
fn a_message_of_another_version_is_a_version_refusal() {
    let other = wire::VERSION.wrapping_add(1);
    assert_eq!(
        wire::decode_box_request(&[other]),
        Err(WireError::Version(format!(
            "a box request of version {other}, and this side reads version {}",
            wire::VERSION
        )))
    );
}

/// A box header longer than the reader's bound is a bound refusal.
#[test]
fn a_box_header_past_the_bound_is_past_a_bound() {
    let mut payload = vec![wire::VERSION];
    payload.extend_from_slice(&[0; 16]);
    payload.extend_from_slice(&[0; mp4::TOP_HEADER_BYTES + 1]);
    assert_eq!(
        wire::decode_box_request(&payload),
        Err(WireError::PastABound(
            "a box header of 33 bytes, past the 32 one is read from".to_owned()
        ))
    );
}

/// A header cut short is a truncation, and a box larger than the file is misplaced.
#[test]
fn a_top_level_box_is_truncated_or_misplaced() {
    assert_eq!(
        mp4::top_level_box(&[0, 0], 0, 1_000),
        Err(Mp4Error::Truncated {
            what: "a box header"
        })
    );
    let mut header = 2_000_u32.to_be_bytes().to_vec();
    header.extend_from_slice(b"free");
    assert_eq!(
        mp4::top_level_box(&header, 0, 1_000),
        Err(Mp4Error::Misplaced(
            "a free box of 2000 bytes at 0, where 1000 remain".to_owned()
        ))
    );
}

/// A track of another object type, and a track with no configuration, each refuse with their own
/// variant.
#[test]
fn an_aac_session_refuses_by_kind() {
    assert_eq!(
        Session::new(0x6B, &[1]).err(),
        Some(AacError::ObjectType(0x6B))
    );
    assert_eq!(
        Session::new(OBJECT_TYPE_MPEG4_AUDIO, &[]).err(),
        Some(AacError::NoConfiguration)
    );
}

/// Table 305's entries for one channel of `bits`-bit samples at 8000 a second, encoded `encoding`.
fn mono(bits: u8, encoding: Encoding) -> SoundFormat {
    SoundFormat {
        rate: 8000,
        channels: 1,
        bits,
        encoding,
    }
}

/// Each sound refusal is its own variant holding the value it names, and says the sentence the
/// refusal said when it was a string — the two spelled across a line in the source included.
#[test]
fn a_sound_the_decoder_does_not_read_is_refused_by_name() {
    let refusals = [
        (
            SoundFormat {
                rate: 0,
                ..mono(8, Encoding::Raw)
            },
            SoundError::NoRate,
            "a sound whose /R is zero samples per second has no speed",
        ),
        (
            SoundFormat {
                channels: 0,
                ..mono(8, Encoding::Raw)
            },
            SoundError::NoChannels,
            "a sound of no channels holds no samples",
        ),
        (
            mono(33, Encoding::Raw),
            SoundError::Bits(33),
            "a 33-bit sample is outside the 1 to 32 bits this decoder reads",
        ),
        (
            mono(16, Encoding::MuLaw),
            SoundError::CompandedBits(16),
            "a G.711 code is eight bits, and the sound states 16-bit codes",
        ),
        (
            mono(12, Encoding::Little),
            SoundError::LittleEndianBits(12),
            "a little-endian WAVE sample is two, three or four whole bytes, and the sound states \
             12 bits",
        ),
        (
            mono(16, Encoding::Float),
            SoundError::FloatBits(16),
            "an IEEE float WAVE sample is 32 bits, and the sound states 16 bits",
        ),
    ];
    for (format, refusal, sentence) in refusals {
        assert_eq!(format.refusal(), Some(refusal.clone()), "{format:?}");
        assert_eq!(refusal.to_string(), sentence);
        assert_eq!(
            sound::decode(&format, &[0; 4], usize::MAX).err(),
            Some(refusal)
        );
    }
}

/// A run whose samples pass what one request may decode names both counts.
#[test]
fn a_run_past_the_request_limit_names_both_counts() {
    let refused = sound::decode(&mono(8, Encoding::Raw), &[0; 16], 15).err();
    assert_eq!(
        refused,
        Some(SoundError::PastTheLimit {
            samples: 16,
            limit: 15
        })
    );
    assert_eq!(
        refused.map(|refusal| refusal.to_string()).as_deref(),
        Some("16 samples are past the 15 one request may decode")
    );
}

/// The RIFF header, then each chunk with its identifier, its size and its body.
fn riff(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut file = b"RIFF\0\0\0\0WAVE".to_vec();
    for (id, body) in chunks {
        file.extend_from_slice(*id);
        let size = u32::try_from(body.len()).unwrap_or(u32::MAX);
        file.extend_from_slice(&size.to_le_bytes());
        file.extend_from_slice(body);
    }
    file
}

/// A `fmt ` chunk's sixteen common fields.
fn format_fields(tag: u16, channels: u16, rate: u32, block_align: u16, bits: u16) -> Vec<u8> {
    let mut fields = Vec::with_capacity(16);
    fields.extend_from_slice(&tag.to_le_bytes());
    fields.extend_from_slice(&channels.to_le_bytes());
    fields.extend_from_slice(&rate.to_le_bytes());
    fields.extend_from_slice(&rate.saturating_mul(u32::from(block_align)).to_le_bytes());
    fields.extend_from_slice(&block_align.to_le_bytes());
    fields.extend_from_slice(&bits.to_le_bytes());
    fields
}

/// The whole file in one window.
fn whole(file: &[u8]) -> Result<wave::Found, WaveError> {
    wave::layout(file, 0, u64::try_from(file.len()).unwrap_or(u64::MAX), None)
}

/// A WAVE file's refusals each name their kind, and a format the sound decoder refuses carries
/// that decoder's refusal whole.
#[test]
fn a_wave_file_the_player_does_not_read_is_refused_by_kind() {
    assert_eq!(whole(b"RIFX\0\0\0\0WAVE"), Err(WaveError::NotWave));
    assert_eq!(
        WaveError::NotWave.to_string(),
        "the file does not begin as a RIFF WAVE file does (\"RIFF\", a size, \"WAVE\")"
    );
    assert_eq!(
        whole(&riff(&[])),
        Err(WaveError::Truncated(
            "the file ends before its data chunk".to_owned()
        ))
    );
    assert_eq!(
        whole(&riff(&[(b"data", &[0, 0])])),
        Err(WaveError::DataBeforeFormat)
    );
    assert_eq!(
        WaveError::DataBeforeFormat.to_string(),
        "the file's data chunk comes before its fmt chunk, and the RIFF WAVE form places the \
         format first"
    );
    assert_eq!(
        whole(&riff(&[(b"fmt ", &[0; 8])])),
        Err(WaveError::Truncated(
            "the file's fmt chunk holds 8 bytes, fewer than the 16 every format begins with"
                .to_owned()
        ))
    );
    assert_eq!(
        whole(&riff(&[(b"fmt ", &format_fields(2, 2, 48_000, 4, 16))])),
        Err(WaveError::Unsupported(
            "the file's format tag 0x0002 is not PCM (1), IEEE float (3), A-law (6) or µ-law \
             (7), the formats this player decodes (RFC 2361)"
                .to_owned()
        ))
    );
    assert_eq!(
        whole(&riff(&[(b"fmt ", &format_fields(1, 2, 8000, 2, 16))])),
        Err(WaveError::Inconsistent(
            "the file's block alignment of 2 bytes is not its 2 channel(s) of 16-bit samples"
                .to_owned()
        ))
    );
    let refused = whole(&riff(&[(b"fmt ", &format_fields(1, 1, 0, 2, 16))]));
    assert_eq!(refused, Err(WaveError::Sound(SoundError::NoRate)));
    assert_eq!(
        refused.err().map(|refusal| refusal.to_string()).as_deref(),
        Some("a sound whose /R is zero samples per second has no speed")
    );
}
