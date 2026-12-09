//! A one-page file encrypted under §7.6.4's standard security handler at revision 2 whose trailer
//! states no `/ID`, so §7.6.4.3.2 Algorithm 2 step (e) hashed an empty first identifier: the file
//! §7.5.6's update cannot be keyed for, which every window's test of the copy encrypted afresh
//! saves into (ADRs 4172, 4219, 5414). One copy, so that the core's test and each window's open the
//! same file.

use std::fmt::Write as _;

use md5::Digest as _;

/// §7.6.4.3.2 Algorithm 2 step (a)'s padding string, which is also the empty password padded.
const PAD: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

/// Table 22's flags: every permission, the reserved bits as the table fixes them.
const FLAGS: i32 = -4;

/// RC4 over `data` under `key` — the cipher Algorithm 4 step (b) names.
fn rc4(key: &[u8], data: &mut [u8]) {
    let mut state: Vec<u8> = (0..=255).collect();
    let mut j: u8 = 0;
    for (i, byte) in (0..256).zip(key.iter().cycle()) {
        j = j.wrapping_add(state[i]).wrapping_add(*byte);
        state.swap(i, usize::from(j));
    }
    let (mut i, mut j) = (0u8, 0u8);
    for byte in data {
        i = i.wrapping_add(1);
        j = j.wrapping_add(state[usize::from(i)]);
        state.swap(usize::from(i), usize::from(j));
        let at = state[usize::from(i)].wrapping_add(state[usize::from(j)]);
        *byte ^= state[usize::from(at)];
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::from("<");
    for byte in bytes {
        let _ = write!(out, "{byte:02X}");
    }
    out.push('>');
    out
}

/// One empty page, encrypted at revision 2 with the empty user password and no `/ID`.
pub(crate) fn document() -> Vec<u8> {
    let owner_entry = [0x4F; 32];
    // Algorithm 2 steps (b) to (i), with step (e)'s identifier empty and n = 5.
    let mut hash = md5::Md5::new();
    hash.update(PAD);
    hash.update(owner_entry);
    hash.update(FLAGS.to_le_bytes());
    let key = hash.finalize()[..5].to_vec();
    // Algorithm 4 step (b).
    let mut user_entry = PAD;
    rc4(&key, &mut user_entry);
    let encrypt = format!(
        "<< /Filter /Standard /V 1 /R 2 /O {} /U {} /P {FLAGS} >>",
        hex(&owner_entry),
        hex(&user_entry)
    );
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>".to_owned(),
        encrypt,
    ];
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (number, object) in (1..).zip(&objects) {
        offsets.push(out.len());
        let _ = write!(out, "{number} 0 obj\n{object}\nendobj\n");
    }
    let xref_at = out.len();
    out.push_str("xref\n0 5\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size 5 /Root 1 0 R /Encrypt 4 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    out.into_bytes()
}
