//! The first thing a worker says: its protocol, its build, and what the kernel actually granted it.
//!
//! **The greeting is a report, never a promise.** A kernel can refuse what a build offers, so
//! what crosses here is [`pdf_sandbox::lockdown::Confinement`] as
//! [`pdf_sandbox::lockdown::apply_for`] returned it — and a host that believed itself confined
//! and was not is the failure the whole arrangement exists to prevent.
//!
//! The [`Identity`] is the caller's: its eight-byte magic names the *protocol*, so that a worker
//! speaking another one on this wire is refused at its first bytes, and its build stamp names the
//! *sources* the protocol was built from, so that a worker built from another tree is refused
//! too, by name, although its magic is the same (review 2385's W05, ADR 4123). A magic that is
//! moved by hand is a promise every wire change keeps; the stamp moves with every change to the
//! sources on either end, so no change has to remember it.

use pdf_sandbox::lockdown::{Confinement, LandlockLevel, SystemCalls};

/// Length of a greeting: the magic, the build stamp, the Landlock level, the memory ceiling, and
/// which mechanism holds the worker's operations — none, seccomp or Seatbelt.
pub const LEN: usize = 8 + 8 + 1 + 8 + 1;

/// What a protocol's two ends must share before either reads a frame of the other's: the
/// protocol, and the build of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    /// The protocol's name on the wire, which a protocol's owner moves when its format changes
    /// incompatibly.
    pub magic: [u8; 8],
    /// A hash of the sources on both ends: `build_stamp.rs`, run as the protocol crate's build
    /// script, writes it into `CONFINED_BUILD`.
    pub build: u64,
}

impl Identity {
    /// The identity of `magic` built as `build`, sixteen hexadecimal digits as `build_stamp.rs`
    /// writes them: `Identity::new(MAGIC, env!("CONFINED_BUILD"))`.
    ///
    /// # Panics
    ///
    /// Where `build` is not hexadecimal digits that fit sixty-four bits. It is evaluated in a
    /// constant, so that panic is a build that fails rather than a process that does.
    #[must_use]
    #[expect(
        clippy::panic,
        reason = "a constant's evaluation has no other way to fail, and it fails the build"
    )]
    pub const fn new(magic: &[u8; 8], build: &str) -> Self {
        let Ok(build) = u64::from_str_radix(build, 16) else {
            panic!("a build stamp is sixteen hexadecimal digits, as build_stamp.rs writes it");
        };
        Self {
            magic: *magic,
            build,
        }
    }
}

/// Why a greeting was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unlike {
    /// Not a greeting under this magic: another protocol, or not a worker at all.
    NotAGreeting,
    /// This protocol's greeting from a worker built from other sources.
    OtherBuild {
        /// The stamp the worker sent.
        theirs: u64,
    },
}

/// Encodes a worker's greeting as `identity`.
#[must_use]
pub fn encode(identity: &Identity, confinement: Confinement) -> [u8; LEN] {
    let mut greeting = [0u8; LEN];
    let (magic, rest) = greeting.split_at_mut(8);
    magic.copy_from_slice(&identity.magic);
    let (build, rest) = rest.split_at_mut(8);
    build.copy_from_slice(&identity.build.to_be_bytes());
    let (level, rest) = rest.split_at_mut(1);
    level[0] = match confinement.landlock {
        LandlockLevel::Enforced => 2,
        LandlockLevel::Partial => 1,
        LandlockLevel::Unavailable => 0,
    };
    let (limit, filtered) = rest.split_at_mut(8);
    limit.copy_from_slice(&confinement.address_space_limit.to_be_bytes());
    filtered[0] = match confinement.system_calls {
        SystemCalls::Unfiltered => 0,
        SystemCalls::Filtered => 1,
        SystemCalls::Seatbelt => 2,
    };
    greeting
}

/// Reads a greeting a worker wrote as `identity`.
///
/// # Errors
///
/// [`Unlike::NotAGreeting`] where the magic is another or a field holds what [`encode`] never
/// writes, and [`Unlike::OtherBuild`] where only the build stamp differs.
pub fn parse(identity: &Identity, greeting: &[u8; LEN]) -> Result<Confinement, Unlike> {
    let (magic, rest) = greeting.split_at(8);
    if magic != identity.magic {
        return Err(Unlike::NotAGreeting);
    }
    let (build, rest) = rest.split_at(8);
    let build = u64::from_be_bytes(build.try_into().map_err(|_| Unlike::NotAGreeting)?);
    let (level, rest) = rest.split_at(1);
    let landlock = match level.first() {
        Some(2) => LandlockLevel::Enforced,
        Some(1) => LandlockLevel::Partial,
        Some(0) => LandlockLevel::Unavailable,
        _ => return Err(Unlike::NotAGreeting),
    };
    let (limit, filtered) = rest.split_at(8);
    let limit: [u8; 8] = limit.try_into().map_err(|_| Unlike::NotAGreeting)?;
    let system_calls = match filtered.first() {
        Some(2) => SystemCalls::Seatbelt,
        Some(1) => SystemCalls::Filtered,
        Some(0) => SystemCalls::Unfiltered,
        _ => return Err(Unlike::NotAGreeting),
    };
    // Checked after the fields, so that a greeting that is noise past its magic is named as noise
    // rather than as a build.
    if build != identity.build {
        return Err(Unlike::OtherBuild { theirs: build });
    }
    Ok(Confinement {
        landlock,
        address_space_limit: u64::from_be_bytes(limit),
        system_calls,
    })
}

#[cfg(test)]
mod tests {
    use pdf_sandbox::lockdown::{Confinement, LandlockLevel, SystemCalls};

    use super::{Identity, LEN, Unlike, encode, parse};

    const MINE: Identity = Identity::new(b"TESTMGC1", "00000000000000a1");
    const THEIRS: Identity = Identity::new(b"TESTMGC2", "00000000000000a1");
    /// This protocol, from another tree.
    const OLDER: Identity = Identity::new(b"TESTMGC1", "00000000000000a0");

    #[test]
    fn a_greeting_carries_all_three_facts() {
        let confinement = Confinement {
            landlock: LandlockLevel::Partial,
            address_space_limit: 4 << 30,
            system_calls: SystemCalls::Filtered,
        };
        assert_eq!(parse(&MINE, &encode(&MINE, confinement)), Ok(confinement));
    }

    /// A worker in a Seatbelt profile is read back as one, and not as a filtered or an unconfined
    /// one: the three mechanisms are three bytes (ADR 4521).
    #[test]
    fn a_seatbelt_greeting_is_read_as_seatbelt() {
        let confinement = Confinement {
            landlock: LandlockLevel::Unavailable,
            address_space_limit: 96 << 20,
            system_calls: SystemCalls::Seatbelt,
        };
        let parsed = parse(&MINE, &encode(&MINE, confinement));
        assert_eq!(parsed, Ok(confinement));
        assert!(parsed.is_ok_and(|parsed| parsed.is_enforced()));
    }

    /// **The property two protocols on one wire depend on**: a worker speaking the other one is
    /// refused at its first bytes rather than answering a question it will misread.
    #[test]
    fn a_greeting_under_another_magic_is_not_a_greeting() {
        let confinement = Confinement {
            landlock: LandlockLevel::Enforced,
            address_space_limit: 0,
            system_calls: SystemCalls::Unfiltered,
        };
        assert_eq!(
            parse(&MINE, &encode(&THEIRS, confinement)),
            Err(Unlike::NotAGreeting)
        );
    }

    /// Review 2385's W05: a worker of this protocol built from other sources says so in its
    /// greeting, and is refused by name although its magic is this one.
    #[test]
    fn a_greeting_from_another_build_is_refused_by_name() {
        let confinement = Confinement {
            landlock: LandlockLevel::Enforced,
            address_space_limit: 0,
            system_calls: SystemCalls::Filtered,
        };
        assert_eq!(
            parse(&MINE, &encode(&OLDER, confinement)),
            Err(Unlike::OtherBuild { theirs: 0xa0 })
        );
    }

    #[test]
    fn noise_is_not_a_greeting() {
        let mut noise = [0u8; LEN];
        noise[0] = b'X';
        assert_eq!(parse(&MINE, &noise), Err(Unlike::NotAGreeting));
    }
}
