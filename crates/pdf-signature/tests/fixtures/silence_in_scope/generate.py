#!/usr/bin/env python3
"""Writes the silence-in-scope fixtures into the directory this script is run from: lists and
responses whose silence about a certificate is or is not evidence that it was not revoked.

RFC 5280 section 3.3 lets a CRL issuer drop a revoked certificate's entry once one regularly
scheduled list issued past the certificate's validity has carried it, so a list or an OCSP
response issued after a certificate expired may be silent about its revocation (ADR 4364). One CA,
one leaf that expires on 2027-01-01, and material issued on either side of that day, with and
without X.509's `expiredCertsOnCRL`. Every key is generated here and discarded; nothing names a
real server.

Section 5.3: "If a CRL contains a critical CRL entry extension that the application cannot process,
then the application MUST NOT use that CRL to determine the status of any certificates." So three
more lists, issued before the expiry: one whose only entry (another serial) carries a critical
entry extension under an unregistered identifier, the same marked non-critical, and one that lists
the leaf itself with it (ADR 4365). Run with Python's `cryptography` package: `python3 -I generate.py`.
"""

import datetime

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.x509 import ocsp
from cryptography.x509.oid import NameOID, ObjectIdentifier

UTC = datetime.timezone.utc
CA_NOT_BEFORE = datetime.datetime(2026, 1, 1, tzinfo=UTC)
CA_NOT_AFTER = datetime.datetime(2036, 1, 1, tzinfo=UTC)
LEAF_NOT_AFTER = datetime.datetime(2027, 1, 1, tzinfo=UTC)
BEFORE_EXPIRY = datetime.datetime(2026, 12, 1, tzinfo=UTC)
AFTER_EXPIRY = datetime.datetime(2027, 2, 1, tzinfo=UTC)
NEXT_UPDATE = datetime.datetime(2027, 6, 1, tzinfo=UTC)
KEPT_FROM = datetime.datetime(2026, 6, 1, tzinfo=UTC)
KEPT_TOO_LATE = datetime.datetime(2027, 1, 15, tzinfo=UTC)
EXPIRED_CERTS_ON_CRL = ObjectIdentifier("2.5.29.60")


def name(common):
    return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, common)])


def generalized_time(moment):
    text = moment.strftime("%Y%m%d%H%M%SZ").encode()
    return bytes([0x18, len(text)]) + text


def usage(authority):
    return x509.KeyUsage(
        digital_signature=not authority, content_commitment=False, key_encipherment=False,
        data_encipherment=False, key_agreement=False, key_cert_sign=authority,
        crl_sign=authority, encipher_only=False, decipher_only=False)


ca_key = ec.generate_private_key(ec.SECP256R1())
leaf_key = ec.generate_private_key(ec.SECP256R1())
ca = (
    x509.CertificateBuilder()
    .subject_name(name("quorra silence-in-scope test CA"))
    .issuer_name(name("quorra silence-in-scope test CA"))
    .public_key(ca_key.public_key())
    .serial_number(0x100)
    .not_valid_before(CA_NOT_BEFORE)
    .not_valid_after(CA_NOT_AFTER)
    .add_extension(x509.BasicConstraints(ca=True, path_length=None), critical=True)
    .add_extension(usage(True), critical=True)
    .sign(ca_key, hashes.SHA256())
)
leaf = (
    x509.CertificateBuilder()
    .subject_name(name("quorra silence-in-scope test leaf"))
    .issuer_name(ca.subject)
    .public_key(leaf_key.public_key())
    .serial_number(0x101)
    .not_valid_before(CA_NOT_BEFORE)
    .not_valid_after(LEAF_NOT_AFTER)
    .add_extension(x509.BasicConstraints(ca=False, path_length=None), critical=True)
    .add_extension(usage(False), critical=True)
    .sign(ca_key, hashes.SHA256())
)


UNREGISTERED = ObjectIdentifier("1.3.6.1.4.1.55555.1")


def entry(serial, critical):
    return (
        x509.RevokedCertificateBuilder()
        .serial_number(serial)
        .revocation_date(KEPT_FROM)
        .add_extension(x509.UnrecognizedExtension(UNREGISTERED, b"\x05\x00"), critical=critical)
        .build()
    )


def crl(this_update, kept_from=None, entries=()):
    builder = (
        x509.CertificateRevocationListBuilder()
        .issuer_name(ca.subject)
        .last_update(this_update)
        .next_update(NEXT_UPDATE)
        .add_extension(x509.CRLNumber(1), critical=False)
    )
    for revoked in entries:
        builder = builder.add_revoked_certificate(revoked)
    if kept_from is not None:
        builder = builder.add_extension(
            x509.UnrecognizedExtension(EXPIRED_CERTS_ON_CRL, generalized_time(kept_from)),
            critical=False)
    return builder.sign(ca_key, hashes.SHA256()).public_bytes(serialization.Encoding.DER)


def good(this_update):
    return (
        ocsp.OCSPResponseBuilder()
        .add_response(cert=leaf, issuer=ca, algorithm=hashes.SHA1(),
                      cert_status=ocsp.OCSPCertStatus.GOOD, this_update=this_update,
                      next_update=NEXT_UPDATE, revocation_time=None, revocation_reason=None)
        .responder_id(ocsp.OCSPResponderEncoding.HASH, ca)
        .sign(ca_key, hashes.SHA256())
        .public_bytes(serialization.Encoding.DER)
    )


outputs = {
    "ca.der": ca.public_bytes(serialization.Encoding.DER),
    "leaf.der": leaf.public_bytes(serialization.Encoding.DER),
    "before-expiry.crl": crl(BEFORE_EXPIRY),
    "after-expiry.crl": crl(AFTER_EXPIRY),
    "after-expiry-kept.crl": crl(AFTER_EXPIRY, KEPT_FROM),
    "after-expiry-kept-too-late.crl": crl(AFTER_EXPIRY, KEPT_TOO_LATE),
    "good-before-expiry.ocsp": good(BEFORE_EXPIRY),
    "entry-critical.crl": crl(BEFORE_EXPIRY, entries=[entry(0x999, True)]),
    "entry-non-critical.crl": crl(BEFORE_EXPIRY, entries=[entry(0x999, False)]),
    "leaf-listed-critical.crl": crl(BEFORE_EXPIRY, entries=[entry(0x101, True)]),
    "good-after-expiry.ocsp": good(AFTER_EXPIRY),
}
for file, data in outputs.items():
    with open(file, "wb") as out:
        out.write(data)
