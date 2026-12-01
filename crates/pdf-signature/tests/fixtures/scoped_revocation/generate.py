#!/usr/bin/env python3
"""Writes the scoped-revocation fixtures into the directory this script is run from.

RFC 5280 section 6.3.3 over distribution points that name another CRL issuer (an indirect CRL,
section 5.2.5's `indirectCRL` and section 5.3.3's `certificateIssuer`) or a subset of the reasons
(a partitioned CRL, `reasons` and `onlySomeReasons`). Every key is generated here and discarded;
nothing names a real server. Run with Python's `cryptography` package: `python3 -I generate.py`.
"""

import datetime

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.x509.oid import NameOID

NOT_BEFORE = datetime.datetime(2026, 1, 1, tzinfo=datetime.timezone.utc)
NOT_AFTER = datetime.datetime(2036, 1, 1, tzinfo=datetime.timezone.utc)
THIS_UPDATE = datetime.datetime(2026, 9, 1, tzinfo=datetime.timezone.utc)
NEXT_UPDATE = datetime.datetime(2027, 9, 1, tzinfo=datetime.timezone.utc)
R = x509.ReasonFlags
COMPROMISE = frozenset({R.key_compromise, R.ca_compromise, R.aa_compromise})
ROUTINE = frozenset({R.affiliation_changed, R.superseded, R.cessation_of_operation,
                     R.certificate_hold, R.privilege_withdrawn})


def name(common):
    return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, common)])


def uri(path):
    return x509.UniformResourceIdentifier("http://crl.example.test/" + path)


def key():
    return ec.generate_private_key(ec.SECP256R1())


def certificate(subject, subject_key, issuer, issuer_key, serial, authority, usage, points=None):
    builder = (
        x509.CertificateBuilder()
        .subject_name(subject)
        .issuer_name(issuer)
        .public_key(subject_key.public_key())
        .serial_number(serial)
        .not_valid_before(NOT_BEFORE)
        .not_valid_after(NOT_AFTER)
        .add_extension(x509.BasicConstraints(ca=authority, path_length=None), critical=True)
        .add_extension(usage, critical=True)
    )
    if points is not None:
        builder = builder.add_extension(x509.CRLDistributionPoints(points), critical=False)
    return builder.sign(issuer_key, hashes.SHA256())


def usage(sign_certificates, sign_lists, sign_documents):
    return x509.KeyUsage(
        digital_signature=sign_documents, content_commitment=False, key_encipherment=False,
        data_encipherment=False, key_agreement=False, key_cert_sign=sign_certificates,
        crl_sign=sign_lists, encipher_only=False, decipher_only=False)


def entry(serial, reason=None, issuer=None):
    builder = x509.RevokedCertificateBuilder().serial_number(serial).revocation_date(THIS_UPDATE)
    if reason is not None:
        builder = builder.add_extension(x509.CRLReason(reason), critical=False)
    if issuer is not None:
        builder = builder.add_extension(
            x509.CertificateIssuer([x509.DirectoryName(issuer)]), critical=True)
    return builder.build()


def crl(issuer, issuer_key, entries, scope=None):
    builder = (
        x509.CertificateRevocationListBuilder()
        .issuer_name(issuer)
        .last_update(THIS_UPDATE)
        .next_update(NEXT_UPDATE)
        .add_extension(x509.CRLNumber(1), critical=False)
    )
    if scope is not None:
        builder = builder.add_extension(scope, critical=True)
    for revoked in entries:
        builder = builder.add_revoked_certificate(revoked)
    return builder.sign(issuer_key, hashes.SHA256())


def scope(points=None, reasons=None, indirect=False, user=False, authority=False):
    return x509.IssuingDistributionPoint(
        full_name=points, relative_name=None, only_contains_user_certs=user,
        only_contains_ca_certs=authority, only_some_reasons=reasons, indirect_crl=indirect,
        only_contains_attribute_certs=False)


def write(file, value):
    with open(file, "wb") as out:
        out.write(value.public_bytes(serialization.Encoding.DER))


root_key, ca_key, signer_key, stranger_key, stray_signer_key = key(), key(), key(), key(), key()
ROOT, CA, SIGNER = name("scoped revocation root"), name("scoped revocation CA"), name(
    "scoped revocation list signer")
STRANGER = name("scoped revocation stranger root")
root = certificate(ROOT, root_key, ROOT, root_key, 1, True, usage(True, True, False))
ca = certificate(CA, ca_key, ROOT, root_key, 2, True, usage(True, True, False))
signer = certificate(SIGNER, signer_key, ROOT, root_key, 3, False, usage(False, True, True))
stranger = certificate(STRANGER, stranger_key, STRANGER, stranger_key, 1, True,
                       usage(True, True, False))
# The same name as the signer under another anchor: section 6.3.3 (f)'s "same trust anchor".
stray_signer = certificate(SIGNER, stray_signer_key, STRANGER, stranger_key, 2, False,
                           usage(False, True, True))

INDIRECT_POINT = [x509.DistributionPoint([uri("indirect.crl")], None, None,
                                         [x509.DirectoryName(SIGNER)])]
PARTITIONED_POINTS = [
    x509.DistributionPoint([uri("compromise.crl")], None, COMPROMISE, None),
    x509.DistributionPoint([uri("routine.crl")], None, ROUTINE, None),
]
leaf_kept = certificate(name("indirect, not listed"), key(), CA, ca_key, 0x1001, False,
                        usage(False, False, True), INDIRECT_POINT)
leaf_named = certificate(name("indirect, named"), key(), CA, ca_key, 0x1002, False,
                         usage(False, False, True), INDIRECT_POINT)
leaf_carried = certificate(name("indirect, carried forward"), key(), CA, ca_key, 0x1003, False,
                           usage(False, False, True), INDIRECT_POINT)
leaf_partitioned = certificate(name("partitioned, not listed"), key(), CA, ca_key, 0x2001, False,
                               usage(False, False, True), PARTITIONED_POINTS)
leaf_compromised = certificate(name("partitioned, compromised"), key(), CA, ca_key, 0x2002, False,
                               usage(False, False, True), PARTITIONED_POINTS)

# Entry 1 names a serial the root issued (section 5.3.3's certificateIssuer), so the CA's
# certificate 0x1001 is not on it; entry 2 is the CA's 0x1002; entry 3 states no issuer and is
# carried forward from entry 2, so it is the CA's 0x1003.
indirect_entries = [
    entry(0x1001, R.key_compromise, ROOT),
    entry(0x1002, R.key_compromise, CA),
    entry(0x1003, R.superseded),
]
indirect_scope = scope(points=[uri("indirect.crl")], indirect=True)
write("root.der", root)
write("ca.der", ca)
write("signer.der", signer)
write("stranger.der", stranger)
write("stray-signer.der", stray_signer)
write("leaf-kept.der", leaf_kept)
write("leaf-named.der", leaf_named)
write("leaf-carried.der", leaf_carried)
write("leaf-partitioned.der", leaf_partitioned)
write("leaf-compromised.der", leaf_compromised)
write("root.crl", crl(ROOT, root_key, []))
write("indirect.crl", crl(SIGNER, signer_key, indirect_entries, indirect_scope))
write("stray-indirect.crl", crl(SIGNER, stray_signer_key, indirect_entries, indirect_scope))
write("compromise.crl", crl(CA, ca_key, [entry(0x2002, R.key_compromise)],
                            scope(points=[uri("compromise.crl")], reasons=COMPROMISE)))
write("routine.crl", crl(CA, ca_key, [], scope(points=[uri("routine.crl")], reasons=ROUTINE)))
write("authorities-only.crl", crl(CA, ca_key, [], scope(authority=True)))
write("users-only.crl", crl(ROOT, root_key, [], scope(user=True)))
