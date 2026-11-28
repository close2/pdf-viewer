import sys
def lzw(data, early=1):
    bits=''.join(f'{b:08b}' for b in data); pos=0
    table=[bytes([i]) for i in range(256)]+[None,None]; width=9; out=b''; prev=None
    while pos+width<=len(bits):
        code=int(bits[pos:pos+width],2); pos+=width
        if code==256: table=table[:258]; width=9; prev=None; continue
        if code==257: break
        if code<len(table): entry=table[code]
        elif code==len(table) and prev: entry=prev+prev[:1]
        else: raise Exception('bad')
        out+=entry
        if prev is not None: table.append(prev+entry[:1])
        prev=entry
        n=len(table)+early
        width = 9 if n<=512 else 10 if n<=1024 else 11 if n<=2048 else 12
    return out
r=lzw(bytes([0x80,0x0B,0x60,0x50,0x22,0x0C,0x0C,0x85,0x01]))
print(list(r), r.hex(' '))
