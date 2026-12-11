//! Where a URL a document chose may make this program connect: the address classes a reader is
//! asked about, or that are refused, before anything is sent (`doc/questions/A1755`, ADR 4436).
//!
//! # Why the address and not the name
//!
//! A host name says nothing reliable about where it leads: `localhost`, a name a resolver maps to
//! `10.0.0.5`, and a name whose record changes between two lookups all look like any other name. So
//! the check is made on the **addresses the name resolved to**, and the connection is then made to
//! **exactly those addresses** — the HTTP client is handed them in place of a resolver of its own
//! (`Pinned`), so there is no second lookup a record could change under. A literal address is
//! the same case with the lookup taking no time.
//!
//! # Which addresses
//!
//! IANA's IPv4 and IPv6 Special-Purpose Address Registries, which RFC 6890 section 2.2 created and
//! whose columns section 2.2.1 defines, mark each block "Globally Reachable" or not. A block marked
//! *not* globally reachable is one a document-chosen URL could use to reach this machine or the
//! network it sits on rather than the internet, and that is the set [`reserved`] answers for —
//! together with the multicast blocks, which IANA keeps in registries of their own, and the
//! deprecated site-local block. They fall into the five classes [`AddressClass`] names, the four
//! the owner listed (loopback, link-local, private, unspecified) and a fifth for the rest of the
//! registries' blocks, each named with its block and its defining document.
//!
//! An address that **carries an IPv4 address inside it** — RFC 4291 section 2.5.5.2's IPv4-mapped
//! form, RFC 6052's translation prefix and RFC 3056's 6to4 — is judged by the IPv4 address it
//! carries, because that is the host a dual-stack socket or a translator delivers it to.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use ureq::unversioned::resolver::{ResolvedSocketAddrs, Resolver};

/// The class of a reserved address, as the question and the refusal name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddressClass {
    /// RFC 4291 section 2.5.2's `::` and RFC 1122 section 3.2.1.3's `0.0.0.0/8`: an address that
    /// stands for no host, which a socket connects to as this machine.
    Unspecified,
    /// This machine itself: `127.0.0.0/8` and `::1`.
    Loopback,
    /// The link this machine is on, reached without a router: `169.254.0.0/16` (where a cloud
    /// machine's metadata service answers) and `fe80::/10`.
    LinkLocal,
    /// A network behind this machine's router: RFC 1918's three blocks, RFC 6598's shared space,
    /// RFC 4193's unique-local `fc00::/7` and their kin.
    Private,
    /// The registries' other blocks no public server is on: documentation, benchmarking,
    /// protocol assignments, multicast, broadcast and the reserved remainder.
    SpecialPurpose,
}

impl AddressClass {
    /// The class's name in the sentence a person reads.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unspecified => "unspecified",
            Self::Loopback => "loopback",
            Self::LinkLocal => "link-local",
            Self::Private => "private",
            Self::SpecialPurpose => "special-purpose",
        }
    }
}

/// What [`reserved`] found an address to be: its class, and the registry entry that says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reserved {
    /// The class the question names.
    pub class: AddressClass,
    /// The block as the registry writes it, with the registry's name for it.
    pub block: &'static str,
    /// The document that defines the block.
    pub source: &'static str,
}

/// One address a URL's host resolved to that is not on the public internet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// The address, as resolved.
    pub address: IpAddr,
    /// What it is.
    pub reserved: Reserved,
}

impl std::fmt::Display for Found {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}, a {} address ({}, {})",
            self.address,
            self.reserved.class.as_str(),
            self.reserved.block,
            self.reserved.source
        )
    }
}

/// The word a reader types to send the requests a document chooses through a proxy: `--proxy
/// http://host:port` (`doc/questions/A1845`, ADR 4501).
///
/// **This program's own setting, and only it.** The `HTTP_PROXY`, `HTTPS_PROXY` and `ALL_PROXY`
/// variables are not read for a request a document chose: a proxy resolves the host on its own
/// side, so the address check this module makes would be of an address nothing connects to, and a
/// variable is something this machine set for every program rather than something the reader said
/// to this one. Unset by default, which is the checked path with no proxy at all.
pub const PROXY: &str = "--proxy";

/// A proxy the reader configured with [`PROXY`]: an HTTP `CONNECT` proxy, reached in the clear
/// (`http://`) or over TLS (`https://`).
///
/// **Only those two schemes**, because each names the target to the proxy by its name and lets the
/// proxy resolve it. A SOCKS4 proxy takes an address, which would put a lookup of this machine's
/// own back under a request that then goes unchecked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proxy {
    /// The URI as the reader wrote it, which is what the HTTP client is built from.
    written: String,
    /// `host:port`, with the scheme's port where none was written: what the question names as the
    /// address reached. The credentials a URI may carry are not in it.
    reached: String,
}

impl Proxy {
    /// `host:port`: the address a request through this proxy reaches.
    #[must_use]
    pub fn reached(&self) -> &str {
        &self.reached
    }

    /// The HTTP client's proxy, as [`proxy`] checked it could be built.
    pub(crate) fn client(&self) -> Result<ureq::Proxy, ureq::Error> {
        ureq::Proxy::new(&self.written)
    }
}

/// The proxy [`PROXY`]'s value names, or the [`crate::WordError`] that refuses it.
///
/// # Errors
///
/// [`crate::WordError::NotAnHttpProxy`], [`crate::WordError::NotAProxyUri`] or
/// [`crate::WordError::ProxyNamesNoHost`]: the value is not an `http://` or `https://` URI with a
/// host.
pub fn proxy(value: &str) -> Result<Proxy, crate::WordError> {
    let value_given = || value.to_owned();
    let scheme = value
        .split_once("://")
        .map(|(scheme, _)| scheme.to_ascii_lowercase());
    if !matches!(scheme.as_deref(), Some("http" | "https")) {
        return Err(crate::WordError::NotAnHttpProxy {
            value: value_given(),
        });
    }
    // `ureq`'s own error says less than the variant: the scheme is already known to be HTTP, so
    // what it refused is the rest of the URI.
    let client = ureq::Proxy::new(value).map_err(|_| crate::WordError::NotAProxyUri {
        value: value_given(),
    })?;
    if client.host().is_empty() {
        return Err(crate::WordError::ProxyNamesNoHost {
            value: value_given(),
        });
    }
    Ok(Proxy {
        written: value.to_owned(),
        reached: format!("{}:{}", client.host(), client.port()),
    })
}

/// Where one transmission may connect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// Only addresses [`reserved`] answers `None` for: the public internet. What every request
    /// starts at, and the only reach a revocation fetch ever has.
    Public,
    /// The public internet and these addresses, which the person agreed to after a question that
    /// named each one's class (`crate::submit::Unreached::question`).
    Agreed(Vec<IpAddr>),
    /// Through the proxy the reader configured, which the person agreed to after a question that
    /// named it as the address reached (`doc/questions/A1845`, ADR 4501). The host is not
    /// resolved here: the proxy resolves it on its own side.
    Proxied(Proxy),
}

impl Reach {
    /// Whether this reach admits `address`, or the reserved block that stops it.
    fn admits(&self, address: IpAddr) -> Result<(), Reserved> {
        match (reserved(address), self) {
            (None, _) => Ok(()),
            (Some(_), Self::Agreed(agreed)) if agreed.contains(&address) => Ok(()),
            (Some(found), _) => Err(found),
        }
    }
}

/// How a host name becomes addresses: the system's resolver in a window, a stub in a test.
///
/// A seam rather than a fixed call so that a test can make a name resolve to a private address
/// without a network or a resolver it does not own.
pub type Lookup = dyn Fn(&str, u16) -> std::io::Result<Vec<SocketAddr>> + Send + Sync;

/// The system's resolver, through `std`'s `ToSocketAddrs`; a literal address is returned as it is
/// without a query.
///
/// # Errors
///
/// The resolver's, where the name does not resolve.
pub fn system_lookup(host: &str, port: u16) -> std::io::Result<Vec<SocketAddr>> {
    Ok((host, port).to_socket_addrs()?.collect())
}

/// [`system_lookup`], shared, as a request hands it to the thread its lookup runs on (ADR 4556).
#[must_use]
pub fn system() -> Arc<Lookup> {
    Arc::new(system_lookup)
}

/// Resolves `host`, waiting at most `within` for the answer, and checks every address against
/// `reach`.
///
/// **The lookup is under the request's ceiling** (ADR 4556): it runs on a thread of its own and
/// is waited for until `within`, the time [`crate::submit::TIMEOUT`] leaves, because neither
/// `std`'s resolver nor the system's `getaddrinfo` takes a deadline, and a resolver that never
/// answers would otherwise hold the reader's request past the ceiling it was promised. A lookup
/// that expires is [`Unresolved::Expired`] and nothing is sent; its thread is left to end when the
/// resolver gives up, with nobody reading its answer. A literal address asks no resolver.
///
/// **All or nothing**: a name that resolves to one public address and one private address is
/// stopped, because which of them a connection reaches is the resolver's order rather than the
/// person's choice — and returning a public address beside a private one is how a name is made to
/// look public. The addresses returned are the ones the connection is then made to.
///
/// # Errors
///
/// [`Unresolved::Lookup`] where the name did not resolve, [`Unresolved::Expired`] where no answer
/// came within `within`, [`Unresolved::Reserved`] with every stopped address where `reach` does
/// not admit them.
pub(crate) fn resolve(
    host: &str,
    port: u16,
    reach: &Reach,
    lookup: &Arc<Lookup>,
    within: Duration,
) -> Result<Vec<SocketAddr>, Unresolved> {
    // RFC 3986 section 3.2.2 brackets an IPv6 literal in a URL; the resolver takes it bare.
    let bare = host
        .strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .unwrap_or(host);
    let addresses = match bare.parse::<IpAddr>() {
        Ok(literal) => vec![SocketAddr::new(literal, port)],
        Err(_) => looked_up(bare, port, lookup, within)?,
    };
    if addresses.is_empty() {
        return Err(Unresolved::Lookup(format!("{bare} resolved to no address")));
    }
    let stopped: Vec<Found> = addresses
        .iter()
        .filter_map(|socket| {
            reach.admits(socket.ip()).err().map(|reserved| Found {
                address: socket.ip(),
                reserved,
            })
        })
        .collect();
    if stopped.is_empty() {
        Ok(addresses)
    } else {
        Err(Unresolved::Reserved(stopped))
    }
}

/// `lookup`'s answer for `host`, from a thread of its own, waited for at most `within`.
fn looked_up(
    host: &str,
    port: u16,
    lookup: &Arc<Lookup>,
    within: Duration,
) -> Result<Vec<SocketAddr>, Unresolved> {
    let (answer, answered) = std::sync::mpsc::channel();
    let lookup = Arc::clone(lookup);
    let name = host.to_owned();
    std::thread::Builder::new()
        .name("lookup".to_owned())
        .spawn(move || {
            // A request that stopped waiting has dropped its end, and an answer nobody will read
            // is owed to nobody: the discard is the request's absence rather than a lost error.
            let _ = answer.send(lookup(&name, port));
        })
        .map_err(|error| Unresolved::Lookup(format!("no thread to resolve {host} on: {error}")))?;
    match answered.recv_timeout(within) {
        Ok(found) => found.map_err(|error| Unresolved::Lookup(error.to_string())),
        Err(RecvTimeoutError::Timeout) => Err(Unresolved::Expired(within)),
        Err(RecvTimeoutError::Disconnected) => Err(Unresolved::Lookup(format!(
            "the lookup of {host} ended without an answer"
        ))),
    }
}

/// Why [`resolve`] returned no address to connect to.
#[derive(Debug)]
pub(crate) enum Unresolved {
    /// The resolver's error.
    Lookup(String),
    /// The resolver did not answer within the time the request had left; the time is the one
    /// waited.
    Expired(Duration),
    /// The addresses `reach` did not admit.
    Reserved(Vec<Found>),
}

/// The HTTP client's resolver for one request: the addresses [`resolve`] checked, whatever the
/// client asks it.
///
/// **This is what closes the gap between the check and the connection**: the client has no
/// resolver of its own to ask a second time, so the address it connects to is one that was
/// checked. It is used with no proxy (`crate::submit`'s agent), since a proxy would resolve the
/// name itself, on its own side.
#[derive(Debug)]
pub(crate) struct Pinned(pub(crate) Vec<SocketAddr>);

impl Resolver for Pinned {
    fn resolve(
        &self,
        _uri: &ureq::http::Uri,
        _config: &ureq::config::Config,
        _timeout: ureq::unversioned::transport::NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let mut addresses = self.empty();
        // `ResolvedSocketAddrs` holds sixteen; a name resolving to more is connected to through
        // its first sixteen, every one of them checked.
        for socket in self.0.iter().take(16) {
            addresses.push(*socket);
        }
        if addresses.is_empty() {
            Err(ureq::Error::HostNotFound)
        } else {
            Ok(addresses)
        }
    }
}

/// The reserved block `address` is in, or `None` for an address on the public internet.
///
/// The blocks are IANA's IPv4 and IPv6 Special-Purpose Address Registries' entries whose
/// "Globally Reachable" column is `False` (RFC 6890 section 2.2.1 defines the column), with the
/// multicast blocks (RFC 5771, RFC 4291 section 2.7) and the deprecated site-local block
/// (RFC 3879 section 4) beside them. The registries' globally reachable entries inside a larger
/// block are left reachable where the registry says so.
#[must_use]
pub fn reserved(address: IpAddr) -> Option<Reserved> {
    match address {
        IpAddr::V4(v4) => reserved_v4(v4),
        IpAddr::V6(v6) => reserved_v6(v6),
    }
}

/// One registry entry: a block, its class, the registry's name for it and its defining document.
const fn entry(class: AddressClass, block: &'static str, source: &'static str) -> Reserved {
    Reserved {
        class,
        block,
        source,
    }
}

/// The IPv4 Special-Purpose Address Registry's blocks that are not globally reachable, and the
/// multicast and broadcast blocks.
fn reserved_v4(address: Ipv4Addr) -> Option<Reserved> {
    use AddressClass::{LinkLocal, Loopback, Private, SpecialPurpose, Unspecified};
    let [a, b, c, d] = address.octets();
    let found = match (a, b, c) {
        (0, _, _) => entry(
            Unspecified,
            "0.0.0.0/8, \"this network\"",
            "RFC 791 section 3.2 and RFC 1122 section 3.2.1.3",
        ),
        (10, _, _) => entry(Private, "10.0.0.0/8, private-use", "RFC 1918 section 3"),
        (100, 64..=127, _) => entry(Private, "100.64.0.0/10, shared address space", "RFC 6598"),
        (127, _, _) => entry(
            Loopback,
            "127.0.0.0/8, loopback",
            "RFC 1122 section 3.2.1.3",
        ),
        (169, 254, _) => entry(
            LinkLocal,
            "169.254.0.0/16, link local",
            "RFC 3927 section 2.1",
        ),
        (172, 16..=31, _) => entry(Private, "172.16.0.0/12, private-use", "RFC 1918 section 3"),
        // The registry marks 192.0.0.9/32 and 192.0.0.10/32 globally reachable inside the block.
        (192, 0, 0) if d == 9 || d == 10 => return None,
        (192, 0, 0) => entry(
            SpecialPurpose,
            "192.0.0.0/24, IETF protocol assignments",
            "RFC 6890 section 2.1",
        ),
        (192, 0, 2) => entry(
            SpecialPurpose,
            "192.0.2.0/24, documentation (TEST-NET-1)",
            "RFC 5737 section 3",
        ),
        (192, 88, 99) => entry(
            SpecialPurpose,
            "192.88.99.0/24, deprecated 6to4 relay anycast",
            "RFC 7526",
        ),
        (192, 168, _) => entry(Private, "192.168.0.0/16, private-use", "RFC 1918 section 3"),
        (198, 18 | 19, _) => entry(
            SpecialPurpose,
            "198.18.0.0/15, benchmarking",
            "RFC 2544 appendix C.2.2",
        ),
        (198, 51, 100) => entry(
            SpecialPurpose,
            "198.51.100.0/24, documentation (TEST-NET-2)",
            "RFC 5737 section 3",
        ),
        (203, 0, 113) => entry(
            SpecialPurpose,
            "203.0.113.0/24, documentation (TEST-NET-3)",
            "RFC 5737 section 3",
        ),
        (224..=239, _, _) => entry(SpecialPurpose, "224.0.0.0/4, multicast", "RFC 5771"),
        (255, 255, 255) if d == 255 => entry(
            SpecialPurpose,
            "255.255.255.255/32, limited broadcast",
            "RFC 919 section 7 and RFC 8190 section 2",
        ),
        (240..=255, _, _) => entry(
            SpecialPurpose,
            "240.0.0.0/4, reserved",
            "RFC 1112 section 4",
        ),
        _ => return None,
    };
    Some(found)
}

/// The IPv6 Special-Purpose Address Registry's blocks that are not globally reachable, the
/// multicast and site-local blocks, and the IPv4 address an embedding form carries.
fn reserved_v6(address: Ipv6Addr) -> Option<Reserved> {
    use AddressClass::{LinkLocal, Loopback, Private, SpecialPurpose, Unspecified};
    let segments = address.segments();
    if address.is_unspecified() {
        return Some(entry(
            Unspecified,
            "::/128, unspecified address",
            "RFC 4291 section 2.5.2",
        ));
    }
    if address.is_loopback() {
        return Some(entry(
            Loopback,
            "::1/128, loopback address",
            "RFC 4291 section 2.5.3",
        ));
    }
    // RFC 4291 section 2.5.5.2's `::ffff:0:0/96`, and RFC 6052 section 2.1's well-known prefix
    // `64:ff9b::/96`: the host is the IPv4 address in the last 32 bits.
    if let Some(v4) = address.to_ipv4_mapped() {
        return reserved_v4(v4);
    }
    if segments[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        let [.., a, b, c, d] = address.octets();
        return reserved_v4(Ipv4Addr::new(a, b, c, d));
    }
    // RFC 3056 section 2's 6to4 `2002::/16` carries its IPv4 address in bits 16 to 47.
    if segments[0] == 0x2002 {
        let [_, _, a, b, c, d, ..] = address.octets();
        return reserved_v4(Ipv4Addr::new(a, b, c, d));
    }
    let found = match segments {
        // RFC 4291 section 2.5.5.1's IPv4-compatible `::/96`, deprecated; `::` and `::1` above.
        [0, 0, 0, 0, 0, 0, _, _] => entry(
            SpecialPurpose,
            "::/96, deprecated IPv4-compatible address",
            "RFC 4291 section 2.5.5.1",
        ),
        [0x64, 0xff9b, 1, ..] => entry(
            Private,
            "64:ff9b:1::/48, local-use IPv4/IPv6 translation",
            "RFC 8215",
        ),
        [0x100, 0, 0, 0, ..] => entry(
            SpecialPurpose,
            "100::/64, discard-only address block",
            "RFC 6666",
        ),
        [0x2001, 0xdb8, ..] => entry(SpecialPurpose, "2001:db8::/32, documentation", "RFC 3849"),
        [0x2001, second, ..] if second < 0x200 => {
            // The registry's globally reachable entries inside `2001::/23`: 2001:1::1/128,
            // 2001:1::2/128, 2001:1::3/128, 2001:3::/32, 2001:4:112::/48, 2001:20::/28 and
            // 2001:30::/28.
            let reachable = matches!(segments, [0x2001, 1, 0, 0, 0, 0, 0, 1..=3])
                || second == 3
                || (second == 4 && segments[2] == 0x112)
                || (0x20..=0x3f).contains(&second);
            if reachable {
                return None;
            }
            entry(
                SpecialPurpose,
                "2001::/23, IETF protocol assignments",
                "RFC 2928",
            )
        }
        [0x3fff, second, ..] if second < 0x1000 => {
            entry(SpecialPurpose, "3fff::/20, documentation", "RFC 9637")
        }
        [0x5f00, ..] => entry(
            SpecialPurpose,
            "5f00::/16, segment routing (SRv6) SIDs",
            "RFC 9602",
        ),
        [first, ..] if first & 0xfe00 == 0xfc00 => {
            entry(Private, "fc00::/7, unique-local", "RFC 4193 section 3.1")
        }
        [first, ..] if first & 0xffc0 == 0xfe80 => entry(
            LinkLocal,
            "fe80::/10, link-local unicast",
            "RFC 4291 section 2.5.6",
        ),
        [first, ..] if first & 0xffc0 == 0xfec0 => entry(
            Private,
            "fec0::/10, deprecated site-local unicast",
            "RFC 3879 section 4",
        ),
        [first, ..] if first & 0xff00 == 0xff00 => entry(
            SpecialPurpose,
            "ff00::/8, multicast",
            "RFC 4291 section 2.7",
        ),
        _ => return None,
    };
    Some(found)
}

#[cfg(test)]
mod tests;
