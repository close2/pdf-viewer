#!/usr/bin/env python3
"""Writes the hierarchy `generate.sh` signs with into the directory this script is run from.

A root; a CA it issued, whose distribution point is the root's list; a list signer it issued; and a
document signer the CA issued, whose one distribution point names the list signer as `cRLIssuer`
(RFC 5280 section 4.2.1.13). The list signer's indirect list (section 5.2.5's `indirectCRL`) states
section 5.2.7's `authorityInfoAccess`, whose `id-ad-caIssuers` names where the list signer's
certificate is published. Every key is generated here; `generate.sh` deletes them.
"""

import datetime

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.serialization import pkcs7
from cryptography.x509.oid import AuthorityInformationAccessOID, ExtendedKeyUsageOID, NameOID

NOT_BEFORE = datetime.datetime(2026, 1, 1, tzinfo=datetime.timezone.utc)
NOT_AFTER = datetime.datetime(2036, 1, 1, tzinfo=datetime.timezone.utc)
THIS_UPDATE = datetime.datetime(2026, 9, 1, tzinfo=datetime.timezone.utc)
NEXT_UPDATE = datetime.datetime(2027, 9, 1, tzinfo=datetime.timezone.utc)
ROOT_LIST = "http://crl.example.test/root.crl"
INDIRECT_LIST = "http://crl.example.test/indirect.crl"
SIGNER_LOCATION = "http://ca.example.test/signer.p7c"


def name(common):
    return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, common)])


def usage(sign_certificates, sign_lists, sign_documents):
    return x509.KeyUsage(
        digital_signature=sign_documents, content_commitment=False, key_encipherment=False,
        data_encipherment=False, key_agreement=False, key_cert_sign=sign_certificates,
        crl_sign=sign_lists, encipher_only=False, decipher_only=False)


def certificate(subject, subject_key, issuer, issuer_key, serial, authority, uses, points=None,
                purpose=False):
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
    if purpose:
        builder = builder.add_extension(
            x509.ExtendedKeyUsage([ExtendedKeyUsageOID.EMAIL_PROTECTION]), critical=False)
    return builder.sign(issuer_key, hashes.SHA256())


def crl(issuer, issuer_key, scope=None, signer_location=None):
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
    return builder.sign(issuer_key, hashes.SHA256())


def der(file, value):
    with open(file, "wb") as out:
        out.write(value.public_bytes(serialization.Encoding.DER))


def pem(file, value):
    with open(file, "wb") as out:
        out.write(value.public_bytes(serialization.Encoding.PEM))


def key_pem(file, key):
    with open(file, "wb") as out:
        out.write(key.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8,
                                    serialization.NoEncryption()))


root_key, ca_key, signer_key, leaf_key = (ec.generate_private_key(ec.SECP256R1())
                                          for _ in range(4))
ROOT, CA, SIGNER = name("fetched list signer root"), name("fetched list signer CA"), name(
    "fetched list signer")
uri = x509.UniformResourceIdentifier
root = certificate(ROOT, root_key, ROOT, root_key, 1, True, usage(True, True, False))
ca = certificate(CA, ca_key, ROOT, root_key, 2, True, usage(True, True, False),
                 [x509.DistributionPoint([uri(ROOT_LIST)], None, None, None)])
signer = certificate(SIGNER, signer_key, ROOT, root_key, 3, False, usage(False, True, False))
leaf = certificate(name("fetched list signer, document signer"), leaf_key, CA, ca_key, 0x10, False,
                   usage(False, False, True),
                   [x509.DistributionPoint([uri(INDIRECT_LIST)], None, None,
                                           [x509.DirectoryName(SIGNER)])], purpose=True)
indirect = x509.IssuingDistributionPoint(
    full_name=[uri(INDIRECT_LIST)], relative_name=None, only_contains_user_certs=False,
    only_contains_ca_certs=False, only_some_reasons=None, indirect_crl=True,
    only_contains_attribute_certs=False)
der("root.der", root)
der("signer.der", signer)
pem("root.pem", root)
pem("ca.pem", ca)
pem("leaf.pem", leaf)
key_pem("leaf.key", leaf_key)
der("root.crl", crl(ROOT, root_key))
der("indirect.crl", crl(SIGNER, signer_key, indirect, SIGNER_LOCATION))
with open("signer.p7c", "wb") as out:
    out.write(pkcs7.serialize_certificates([signer], serialization.Encoding.DER))
