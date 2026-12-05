use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{AddressClass, Lookup, Reach, Unresolved, reserved, resolve, system};

/// The ceiling every test but the deadline's own resolves under: the request's own.
const WITHIN: Duration = crate::submit::TIMEOUT;

fn class(address: &str) -> Option<AddressClass> {
    let parsed: IpAddr = address.parse().expect("the test writes an address");
    reserved(parsed).map(|found| found.class)
}

/// The four classes the owner named, in both families (`doc/questions/A1755`).
#[test]
fn the_owners_four_classes_are_found_in_both_families() {
    use AddressClass::{LinkLocal, Loopback, Private, Unspecified};
    for (address, expected) in [
        ("127.0.0.1", Loopback),
        ("127.255.0.9", Loopback),
        ("::1", Loopback),
        ("0.0.0.0", Unspecified),
        ("::", Unspecified),
        ("169.254.169.254", LinkLocal),
        ("fe80::1", LinkLocal),
        ("10.1.2.3", Private),
        ("172.16.0.1", Private),
        ("172.31.255.255", Private),
        ("192.168.1.1", Private),
        ("100.64.0.1", Private),
        ("fd12:3456::1", Private),
    ] {
        assert_eq!(class(address), Some(expected), "{address}");
    }
}

/// An address that carries an IPv4 address is judged by the one it carries: RFC 4291 section
/// 2.5.5.2's mapped form, RFC 6052's translation prefix and RFC 3056's 6to4.
#[test]
fn an_embedded_ipv4_address_is_judged_by_itself() {
    assert_eq!(class("::ffff:127.0.0.1"), Some(AddressClass::Loopback));
    assert_eq!(class("::ffff:10.0.0.1"), Some(AddressClass::Private));
    assert_eq!(class("64:ff9b::a9fe:a9fe"), Some(AddressClass::LinkLocal));
    assert_eq!(class("2002:c0a8:0101::1"), Some(AddressClass::Private));
    assert_eq!(class("::ffff:8.8.8.8"), None);
    assert_eq!(class("2002:0808:0808::1"), None);
}

/// The registries' other blocks that are not globally reachable, and the reachable entries the
/// IPv4 and IPv6 registries mark inside larger blocks.
#[test]
fn the_special_purpose_blocks_are_found_and_their_reachable_entries_are_not() {
    for address in [
        "192.0.0.1",
        "192.0.2.7",
        "198.18.0.1",
        "198.51.100.1",
        "203.0.113.1",
        "224.0.0.1",
        "240.0.0.1",
        "255.255.255.255",
        "2001:db8::1",
        "2001:2::1",
        "100::1",
        "ff02::1",
        "3fff::1",
    ] {
        assert_eq!(
            class(address),
            Some(AddressClass::SpecialPurpose),
            "{address}"
        );
    }
    for address in [
        "8.8.8.8",
        "1.1.1.1",
        "192.0.0.9",
        "172.32.0.1",
        "100.128.0.1",
        "2606:4700::1111",
        "2001:20::1",
        "2001:1::1",
    ] {
        assert_eq!(class(address), None, "{address}");
    }
}

fn stub(address: &'static str) -> Arc<Lookup> {
    Arc::new(move |_: &str, port| {
        Ok(vec![SocketAddr::new(
            address.parse().expect("an address"),
            port,
        )])
    })
}

/// The check is made on what a name resolves to, and a name resolving to a private address is
/// stopped at [`Reach::Public`] and admitted only where that address was agreed to.
#[test]
fn a_name_is_judged_by_what_it_resolves_to() {
    let private = stub("10.0.0.5");
    let Err(Unresolved::Reserved(found)) =
        resolve("intranet.example", 443, &Reach::Public, &private, WITHIN)
    else {
        panic!("a name resolving to 10.0.0.5 is stopped");
    };
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].reserved.class, AddressClass::Private);
    assert!(found[0].to_string().contains("10.0.0.5, a private address"));

    let agreed = Reach::Agreed(vec!["10.0.0.5".parse().expect("an address")]);
    let addresses = resolve("intranet.example", 443, &agreed, &private, WITHIN)
        .expect("an agreed address is admitted");
    assert_eq!(addresses, [SocketAddr::from(([10, 0, 0, 5], 443))]);

    let public = stub("93.184.215.14");
    assert!(resolve("example.com", 443, &Reach::Public, &public, WITHIN).is_ok());
}

/// A name whose records mix a public and a private address is stopped whole.
#[test]
fn a_name_with_one_private_address_among_public_ones_is_stopped() {
    let mixed: Arc<Lookup> = Arc::new(|_: &str, port| {
        Ok(vec![
            SocketAddr::from(([93, 184, 215, 14], port)),
            SocketAddr::from(([192, 168, 0, 1], port)),
        ])
    });
    assert!(matches!(
        resolve("mixed.example", 80, &Reach::Public, &mixed, WITHIN),
        Err(Unresolved::Reserved(found)) if found.len() == 1
    ));
}

/// A bracketed IPv6 literal reaches the resolver bare.
#[test]
fn a_bracketed_literal_is_resolved_bare() {
    let found = resolve("[::1]", 80, &Reach::Public, &system(), WITHIN);
    assert!(matches!(
        found,
        Err(Unresolved::Reserved(found)) if found[0].reserved.class == AddressClass::Loopback
    ));
}

/// ADR 4556: a resolver that never answers holds the request no longer than its ceiling — the
/// lookup is waited for on a thread of its own until the deadline, and an expired lookup is said
/// as one, naming the ceiling, with nothing sent.
#[test]
fn a_resolver_that_never_answers_expires_at_the_deadline() {
    let silent: Arc<Lookup> = Arc::new(|_: &str, _| {
        std::thread::sleep(Duration::from_mins(10));
        Ok(Vec::new())
    });
    let within = Duration::from_millis(200);
    let began = Instant::now();
    let found = resolve("slow.example", 443, &Reach::Public, &silent, within);
    let waited = began.elapsed();
    assert!(
        matches!(found, Err(Unresolved::Expired(ceiling)) if ceiling == within),
        "{found:?}"
    );
    assert!(waited >= within, "it waited the whole ceiling: {waited:?}");
    assert!(
        waited < Duration::from_secs(10),
        "and not the resolver's own time: {waited:?}"
    );
}

/// A literal address asks no resolver, so no lookup thread and no deadline stand in front of it.
#[test]
fn a_literal_address_asks_no_resolver() {
    let never: Arc<Lookup> = Arc::new(|_: &str, _| panic!("a literal was looked up"));
    let found = resolve(
        "[2606:4700::1111]",
        443,
        &Reach::Public,
        &never,
        Duration::ZERO,
    )
    .expect("a public literal is admitted");
    assert_eq!(
        found,
        [SocketAddr::from((
            "2606:4700::1111".parse::<IpAddr>().expect("an address"),
            443
        ))]
    );
}
