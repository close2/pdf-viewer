# 3977 — A PDF/A-4 file ends at its end-of-file marker

Session 2352. Status: **accepted**. Context: review 2341 finding A01; ISO 19005-4 section 6.1.3;
ISO 32000-2 §7.5.5 and §7.2.3.

ISO 19005-4 section 6.1.3 forbids data after the last end-of-file marker "as described in" ISO
32000-2 §7.5.5, and §7.5.5 says the file's last line "shall contain only the end-of-file marker,
%%EOF". The row `file-structure/nothing-after-the-last-end-of-file-marker` read only the file's last
64 bytes, returned without a finding where it found no marker there, and admitted any run of spaces,
tabs, NULs and end-of-line markers after the marker. So 64 or more bytes of data after `%%EOF`, a
file with no marker at all, and `%%EOF` followed by blanks all passed. The one veraPDF fixture for
the clause carries 8 trailing bytes, inside the window, so the corpus could not see the gap.

The rule now reads the end of the file and admits exactly four endings: the marker alone, or the
marker followed by one end-of-line marker — CR, LF or CR LF, which §7.2.3 makes one marker. That
end-of-line marker is the one that ends the marker's own line. A second one opens a line of its own
that does not hold the marker, and a space or a NUL is a byte of the marker's line that is not the
marker. A file with no marker at its end fails, however far back one stands.

Part 2 is unchanged. Its section 6.1.3 says the same thing in a NOTE, which states no obligation.

**Cost**: none in reading. One read of at most seven bytes replaces one of 64.

Test: `table::file_structure::tests::only_one_end_of_line_marker_may_follow_the_last_end_of_file_marker`.
