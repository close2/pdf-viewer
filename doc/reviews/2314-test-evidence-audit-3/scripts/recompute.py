"""Round 2314's own recomputations; run from the tree's root: python3 -I <this file>."""
import re

spec = open('doc/md/ISO_32000-2_sponsored_EC3.md', encoding='utf-8').read()

# T06: Table D.2, which name StandardEncoding gives octal 351 (0xE9).
for name in ('Oslash', 'Odieresis'):
    row = re.search(r'\|\s*\S+\s*\|\s*' + name + r'\s*\|\s*(\S+)\s*\|', spec)
    print(f'Table D.2 StandardEncoding {name}: {row.group(1)}')
print('0xE9 =', oct(0xE9))

# T01: TN 5176 real operand 30, nibbles 4 9 5 a 5 f -> 495.5; the test asserts 495.
nibbles = '495a5f'
text = ''.join({'a': '.', 'b': 'E', 'c': 'E-', 'e': '-', 'f': ''}.get(n, n) for n in nibbles)
print('nominalWidthX operand reads', float(text))

# T04: Table 294 /B's default.
b = re.search(r'background colour for the rectangle.*?(Default value: [^.]*)', spec)
print('Table 294 /B:', b.group(1))

# D07: 0x40 of 255.
print('0x40/255 =', 0x40 / 255)

# T02: XFA 3.3 page 1062's exceptions.
xfa = open('doc/md/XFA-3_3.md', encoding='utf-8').read()
at = xfa.index('<!-- page 1062 (1062) -->')
print('XFA p1062 exceptions:', re.search(r'Should an intermediate[^.]*\.', xfa[at:]).group(0))

# D01: RFC 5280 section 4.2.1.10's wording.
rfc = ' '.join(open('doc/md/rfc/rfc5280.txt').read().split())
for phrase in ('all addresses on a particular host', 'all addresses at a particular host',
               'The constraint MUST be applied to the host part of the name',
               'For URIs, the constraint applies to the host part of the name'):
    print(f'RFC 5280 holds {phrase!r}:', phrase in rfc)
