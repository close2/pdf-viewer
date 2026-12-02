#!/usr/bin/env python3
"""Writes the alternative-name fixtures into the directory this script is run from.

RFC 5280 section 6.3.3 compares names in two places that section 4.2.1.7's `issuerAltName` reaches:
the distribution point assumed for a list no point names, whose `fullName` "is generated from the
certificate issuer field as well as the certificate issuerAltName extension", and an indirect
list's `certificateIssuer`, which section 5.3.3 says "includes one or more names from the issuer
field and/or issuer alternative name extension of the certificate". The indirect list also states
section 5.2.7's `authorityInfoAccess`, whose `id-ad-caIssuers` names where its signer's certificate
is published. Every key is generated here and discarded; nothing names a real server. Run with
Python's `cryptography` package: `python3 -I generate.py`.
"""

import datetime

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.serialization import pkcs7
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.x509.oid import AuthorityInformationAccessOID, NameOID

NOT_BEFORE = datetime.datetime(2026, 1, 1, tzinfo=datetime.timezone.utc)
NOT_AFTER = datetime.datetime(2036, 1, 1, tzinfo=datetime.timezone.utc)
THIS_UPDATE = datetime.datetime(2026, 9, 1, tzinfo=datetime.timezone.utc)
NEXT_UPDATE = datetime.datetime(2027, 9, 1, tzinfo=datetime.timezone.utc)
R = x509.ReasonFlags
# The CA's alternative name, which only the leaves' `issuerAltName` and the lists state.
ALIAS = x509.UniformResourceIdentifier("http://ca.example.test/")
SIGNER_LOCATION = "http://ca.example.test/signer.der"


def name(common):
    return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, common)])


def uri(path):
    return x509.UniformResourceIdentifier("http://crl.example.test/" + path)


def key():
    return ec.generate_private_key(ec.SECP256R1())


def usage(sign_certificates, sign_lists, sign_documents):
    return x509.KeyUsage(
        digital_signature=sign_documents, content_commitment=False, key_encipherment=False,
        data_encipherment=False, key_agreement=False, key_cert_sign=sign_certificates,
        crl_sign=sign_lists, encipher_only=False, decipher_only=False)


def certificate(subject, subject_key, issuer, issuer_key, serial, authority, uses, points=None,
                alias=False):
    builder = (
        x509.CertificateBuilder()
        .subject_name(subject)
        .issuer_name(issuer)
        .public_key(subject_key.public_key())
        .serial_number(serial)
        .not_valid_before(NOT_BEFORE)
        .not_valid_after(NOT_AFTER)
        .add_extension(x509.BasicConstraints(ca=authority, path_length=None), critical=True)
        .add_extension(uses, critical=True)
    )
    if points is not None:
        builder = builder.add_extension(x509.CRLDistributionPoints(points), critical=False)
    if alias:
        builder = builder.add_extension(x509.IssuerAlternativeName([ALIAS]), critical=False)
    return builder.sign(issuer_key, hashes.SHA256())


def entry(serial, reason, issuer=None):
    builder = (
        x509.RevokedCertificateBuilder()
        .serial_number(serial)
        .revocation_date(THIS_UPDATE)
        .add_extension(x509.CRLReason(reason), critical=False)
    )
    if issuer is not None:
        builder = builder.add_extension(x509.CertificateIssuer(issuer), critical=True)
    return builder.build()


def crl(issuer, issuer_key, entries, scope=None, signer_location=None):
    builder = (
        x509.CertificateRevocationListBuilder()
        .issuer_name(issuer)
        .last_update(THIS_UPDATE)
        .next_update(NEXT_UPDATE)
        .add_extension(x509.CRLNumber(1), critical=False)
    )
    if scope is not None:
        builder = builder.add_extension(scope, critical=True)
    if signer_location is not None:
        builder = builder.add_extension(x509.AuthorityInformationAccess([
            x509.AccessDescription(AuthorityInformationAccessOID.CA_ISSUERS,
                                   x509.UniformResourceIdentifier(signer_location))]),
            critical=False)
    for revoked in entries:
        builder = builder.add_revoked_certificate(revoked)
    return builder.sign(issuer_key, hashes.SHA256())


def scope(points, indirect=False):
    return x509.IssuingDistributionPoint(
        full_name=points, relative_name=None, only_contains_user_certs=False,
        only_contains_ca_certs=False, only_some_reasons=None, indirect_crl=indirect,
        only_contains_attribute_certs=False)


def write(file, value):
    with open(file, "wb") as out:
        out.write(value.public_bytes(serialization.Encoding.DER))


root_key, ca_key, signer_key = key(), key(), key()
ROOT, CA, SIGNER = (name("alternative names root"), name("alternative names CA"),
                    name("alternative names list signer"))
root = certificate(ROOT, root_key, ROOT, root_key, 1, True, usage(True, True, False))
ca = certificate(CA, ca_key, ROOT, root_key, 2, True, usage(True, True, False))
signer = certificate(SIGNER, signer_key, ROOT, root_key, 3, False, usage(False, True, False))

INDIRECT_POINT = [x509.DistributionPoint([uri("indirect.crl")], None, None,
                                         [x509.DirectoryName(SIGNER)])]
leaf = lambda common, serial, **rest: certificate(  # noqa: E731
    name(common), key(), CA, ca_key, serial, False, usage(False, False, True), **rest)
write("root.der", root)
write("ca.der", ca)
write("signer.der", signer)
# What section 4.2.2.1 lets a caIssuers location answer instead: a "certs-only" CMS message.
with open("signer.p7c", "wb") as out:
    out.write(pkcs7.serialize_certificates([signer], serialization.Encoding.DER))
# Named by the alias: listed, not listed, and listed but stating no alias of its issuer.
write("leaf-alias-listed.der", leaf("alias, listed", 0x3001, alias=True))
write("leaf-alias-kept.der", leaf("alias, not listed", 0x3002, alias=True))
write("leaf-plain.der", leaf("no alias, listed", 0x3003))
# Under an indirect list whose entry names the CA by its alias alone.
write("leaf-indirect.der", leaf("indirect, listed by alias", 0x3004, points=INDIRECT_POINT,
                                alias=True))
write("leaf-indirect-plain.der", leaf("indirect, no alias", 0x3005, points=INDIRECT_POINT))
write("root.crl", crl(ROOT, root_key, []))
write("alias.crl", crl(CA, ca_key, [entry(0x3001, R.key_compromise),
                                    entry(0x3003, R.key_compromise)], scope([ALIAS])))
write("indirect.crl", crl(SIGNER, signer_key,
                          [entry(0x3004, R.key_compromise, [ALIAS]),
                           entry(0x3005, R.key_compromise, [ALIAS])],
                          scope([uri("indirect.crl")], indirect=True), SIGNER_LOCATION))
