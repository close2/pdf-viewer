#!/usr/bin/env python3
"""Evaluates the CMYK ICC profile embedded in doc/pdf.js/test/pdfs/bug886717.pdf at seven
patches, from the standards alone, so that a test's expected sRGB bytes come from the profile's
own tables and not from another renderer's output (CLAUDE.md principle 5).

Pipeline, each step written from its clause rather than from the Rust it is checked against:

  1. Profile extraction: a plain stream scan of the PDF (ISO 32000-2 section 7.3.8 stream
     syntax, section 7.4.4 FlateDecode); the stream whose bytes 16..20 are 'CMYK' and 12..16 a
     device class ('prtr' here) is the profile.
  2. Device -> PCS: the rendering intent is media-relative colorimetric, so tag A2B1 (ICC.1:2010
     Table 23 / ICC.1:2022 clause 8.10.2 step b).  The tag here is lut8Type 'mft1'
     (ICC.1 section 10.9 of 2010): input tables, a 4-D CLUT interpolated multilinearly (the 16
     corners of the enclosing cell), output tables.  PCS is Lab, 8-bit encoding (ICC.1:2010
     Table 8 / Annex A.3: L* = v*100/255, a*, b* = v - 128), converted to XYZ with the PCS
     white D50 = (0.9642, 1.0, 0.8249) by Annex A's f^-1 (CIE 15).
  3. Black point compensation, ISO/CD 18619 (2013):
       4.2.3  the source is an output-capable CMYK profile (it carries B2A tags, section 3.5),
              so LocalBlack = T((0,0,0), LabIdentity -> Source, Perceptual): Lab (0,0,0)
              through B2A0; the source black point is L* of T(LocalBlack, Source -> Lab,
              RelativeColorimetric), i.e. LocalBlack through A2B1, clamped to <= 50.
       4.2.4  the destination (sRGB, matrix/TRC, not LUT based) has L* = 0 at RGB (0,0,0), so
              Y_DST = 0.  Section 4.2.2.2's darkest vertex is (0,0,0) for that profile.
       4.2.6  scale = (1 - Y_DST)/(1 - Y_SRC), offset = (1 - scale) * W, with Y(L*) the
              section's own piecewise function.   4.2.7  XYZ_DST = scale*XYZ_SRC + offset.
       (ICC White Paper 40 gives the same equations, T_d = r T_s + (1-r) T_D50.)
  4. XYZ (D50) -> sRGB: Bradford adaptation D50 -> D65 (ICC.1 Annex E.3), the IEC 61966-2-1
     primaries and white (x,y of R, G, B, D65), the sRGB transfer function of IEC 61966-2-1
     section 5.2, clipping to [0,1], and rounding to 8 bits half-up.

Run:  python3 -I tools/cmyk-profile-derivation.py   (from the repository root; needs numpy)
"""
import math
import re
import struct
import zlib
from pathlib import Path

import numpy as np

PDF = Path(__file__).resolve().parent.parent / "doc/pdf.js/test/pdfs/bug886717.pdf"
D50 = np.array([0.9642, 1.0, 0.8249])  # ICC.1 section 7.2.16: the PCS illuminant
PATCHES = [(0, 0, 0, 0), (1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 1, 0),
           (0.5, 0, 0, 0), (0, 0, 0, 1), (1, 1, 1, 1)]
# What the Rust test asserts today, one triple per patch above (paper, C, M, Y, 50% C, K, all).
CURRENT = [(255, 255, 255), (0, 158, 226), (229, 0, 126), (255, 237, 0), (130, 207, 245),
           (27, 27, 24), (0, 0, 0)]


# --- 1. the profile ---------------------------------------------------------------------

def extract_profile(path):
    """The one Flate stream that is a CMYK device-class ICC profile; fails loudly otherwise."""
    data = path.read_bytes()
    found = []
    for m in re.finditer(rb"stream\r?\n", data):
        end = data.find(b"endstream", m.end())
        try:
            body = zlib.decompress(data[m.end():end])
        except zlib.error:
            continue  # not Flate (or not a stream body at all): not ours
        if (len(body) > 128 and body[36:40] == b"acsp" and body[16:20] == b"CMYK"
                and body[12:16] in (b"scnr", b"mntr", b"prtr")):
            found.append(body)
    if len(found) != 1:
        raise SystemExit(f"expected exactly one CMYK profile in {path}, found {len(found)}")
    return found[0]


def tag(profile, signature):
    """The bytes of a tag, from the tag table (ICC.1 section 7.3)."""
    count = struct.unpack(">I", profile[128:132])[0]
    for i in range(count):
        sig, offset, size = struct.unpack(">4sII", profile[132 + 12 * i:144 + 12 * i])
        if sig == signature:
            return profile[offset:offset + size]
    raise SystemExit(f"profile has no {signature!r} tag")


# --- 2. lut8Type ('mft1') ---------------------------------------------------------------

class Lut8:
    """ICC.1:2010 section 10.8: header, 3x3 matrix (used only for an XYZ input, so unused
    here: the inputs are device values or Lab), input tables, CLUT, output tables."""

    def __init__(self, blob):
        if blob[:4] != b"mft1":
            raise SystemExit(f"only lut8Type is implemented, got {blob[:4]!r}")
        self.n_in, self.n_out, self.grid = blob[8], blob[9], blob[10]
        at = 48
        self.in_tables = np.frombuffer(blob, np.uint8, self.n_in * 256, at).reshape(self.n_in, 256) / 255.0
        at += self.n_in * 256
        size = self.grid ** self.n_in * self.n_out
        self.clut = (np.frombuffer(blob, np.uint8, size, at) / 255.0).reshape(
            (self.grid,) * self.n_in + (self.n_out,))
        at += size
        self.out_tables = np.frombuffer(blob, np.uint8, self.n_out * 256, at).reshape(self.n_out, 256) / 255.0

    @staticmethod
    def _table(table, x):
        """Linear interpolation in a 256-entry table indexed by x in [0,1]."""
        return float(np.interp(min(max(x, 0.0), 1.0) * 255.0, np.arange(256), table))

    def apply(self, values):
        """Normalised inputs in [0,1] to normalised outputs in [0,1]."""
        x = [self._table(self.in_tables[i], v) for i, v in enumerate(values)]
        pos = [v * (self.grid - 1) for v in x]
        lo = [min(int(math.floor(p)), self.grid - 2) for p in pos]
        frac = [p - l for p, l in zip(pos, lo)]
        out = np.zeros(self.n_out)
        # Multilinear interpolation (ICC.1 10.10 for lut16, the same rule for lut8): the
        # weighted sum over the 2^n corners of the cell holding the point.
        for corner in range(1 << self.n_in):
            weight, index = 1.0, []
            for i in range(self.n_in):
                bit = (corner >> i) & 1
                weight *= frac[i] if bit else 1.0 - frac[i]
                index.append(lo[i] + bit)
            if weight:
                out += weight * self.clut[tuple(index)]
        return [self._table(self.out_tables[j], out[j]) for j in range(self.n_out)]


# --- 2b. PCS Lab, 8-bit encoding <-> XYZ -------------------------------------------------

def lab8_decode(norm):
    """ICC.1:2010 Table 8 (8-bit PCSLAB): v = norm*255; L* = v*100/255, a*, b* = v - 128."""
    return np.array([norm[0] * 100.0, norm[1] * 255.0 - 128.0, norm[2] * 255.0 - 128.0])


def lab8_encode(lab):
    return [lab[0] / 100.0, (lab[1] + 128.0) / 255.0, (lab[2] + 128.0) / 255.0]


def lab_to_xyz(lab):
    """ICC.1 Annex A.3 / CIE 15: f^-1 piecewise about 6/29, scaled by the PCS white."""
    fy = (lab[0] + 16.0) / 116.0
    f = np.array([fy + lab[1] / 500.0, fy, fy - lab[2] / 200.0])
    inv = np.where(f > 6.0 / 29.0, f ** 3, 3.0 * (6.0 / 29.0) ** 2 * (f - 4.0 / 29.0))
    return inv * D50


# --- 3. black point compensation (ISO/CD 18619:2013 sections 4.2.3, 4.2.6, 4.2.7) --------

def y_of_lightness(L):
    """Section 4.2.6's L* -> Y, with its linear segment below L* = 8."""
    if L > 8.0:
        return ((L + 16.0) / 116.0) ** 3
    return L * ((8.0 + 16.0) / 116.0) ** 3 / 8.0


def source_black_point(a2b, b2a):
    """Section 4.2.3 for an output-capable CMYK source: returns (L*, LocalBlack CMYK)."""
    # Device values live on [0,1]; a table that returns more is clipped to the device range.
    local_black = np.clip(b2a.apply(lab8_encode([0.0, 0.0, 0.0])), 0.0, 1.0)
    lab = lab8_decode(a2b.apply(local_black))
    return min(lab[0], 50.0), local_black


def compensate(xyz, L_source):
    scale = (1.0 - 0.0) / (1.0 - y_of_lightness(L_source))  # Y_DST = 0: sRGB's black is L* 0
    return scale * xyz + (1.0 - scale) * D50


# --- 4. XYZ D50 -> sRGB -----------------------------------------------------------------

def srgb_from_xyz_d50():
    """IEC 61966-2-1 primaries/white, Bradford-adapted from the PCS white D50."""
    def xyz(x, y):
        return np.array([x / y, 1.0, (1 - x - y) / y])
    prim = np.array([xyz(0.64, 0.33), xyz(0.30, 0.60), xyz(0.15, 0.06)]).T
    d65 = xyz(0.3127, 0.3290)  # IEC 61966-2-1 table 1
    m_d65 = prim * np.linalg.solve(prim, d65)  # columns scaled so that RGB (1,1,1) is white
    bradford = np.array([[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]])
    gain = np.diag((bradford @ d65) / (bradford @ D50))
    adapt = np.linalg.inv(bradford) @ gain @ bradford  # ICC.1 Annex E.3, D50 -> D65
    return np.linalg.inv(m_d65) @ adapt


def srgb_encode(v):
    """IEC 61966-2-1 section 5.2 (after clipping to [0,1])."""
    v = min(max(v, 0.0), 1.0)
    return 12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055


def to_byte(v):
    return int(math.floor(v * 255.0 + 0.5))  # round half up, as f32::round does for v >= 0


def main():
    profile = extract_profile(PDF)
    a2b, b2a = Lut8(tag(profile, b"A2B1")), Lut8(tag(profile, b"B2A0"))
    assert (a2b.n_in, a2b.n_out, b2a.n_in, b2a.n_out) == (4, 3, 3, 4)
    L_bp, local = source_black_point(a2b, b2a)
    bp_lab = lab8_decode(a2b.apply(local))
    print(f"profile {len(profile)} bytes, version {profile[8]}.{profile[9] >> 4}, "
          f"A2B1 grid {a2b.grid}, B2A0 grid {b2a.grid}")
    print(f"source black point: LocalBlack CMYK = {np.round(local, 5).tolist()}, "
          f"Lab through A2B1 = {np.round(bp_lab, 3).tolist()}, L* used = {L_bp:.4f}, "
          f"Y_SRC = {y_of_lightness(L_bp):.6f}, scale = {1 / (1 - y_of_lightness(L_bp)):.6f}\n")
    matrix = srgb_from_xyz_d50()
    for patch, want in zip(PATCHES, CURRENT):
        raw = lab_to_xyz(lab8_decode(a2b.apply(list(patch))))
        comp = compensate(raw, L_bp)
        rgb = [srgb_encode(v) for v in matrix @ comp]
        got = tuple(to_byte(v) for v in rgb)
        print(f"CMYK {patch}")
        print(f"  XYZ before BPC {np.round(raw, 5).tolist()}   after {np.round(comp, 5).tolist()}")
        print(f"  sRGB unrounded x255 {[round(float(v) * 255, 3) for v in rgb]}  bytes {got}  "
              f"test has {want}  diff {tuple(g - w for g, w in zip(got, want))}")


if __name__ == "__main__":
    main()
