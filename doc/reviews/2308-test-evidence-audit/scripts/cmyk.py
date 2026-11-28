import itertools
C=[[255,255,255],[0,173,239],[236,0,140],[46,49,146],[255,242,0],[0,166,80],[237,28,36],[54,54,57],[35,31,32],[0,15,36],[36,0,0],[0,0,2],[28,26,0],[0,19,0],[34,0,0],[0,0,0]]
def cmyk(c,m,y,k):
    out=[0,0,0]
    for i,corner in enumerate(C):
        bits=[(i>>b)&1 for b in range(4)]
        w=1
        for v,bit in zip((c,m,y,k),bits): w*= v if bit else 1-v
        for j in range(3): out[j]+=w*corner[j]/255
    return tuple(round(min(max(x,0),1)*255) for x in out)
print(cmyk(.5,0,0,0),cmyk(0,0,0,.25),cmyk(.25,.25,.25,0))
# multiplicative model of overprints from the single-ink appearances
ink={'c':(0,173,239),'m':(236,0,140),'y':(255,242,0),'k':(35,31,32)}
def mul(*ks):
    r=[255,255,255]
    for k in ks: r=[a*b/255 for a,b in zip(r,ink[k])]
    return tuple(round(x) for x in r)
for combo in ['my','cy','cm','cmy','ck','mk','cmk','yk','cyk','myk']: print(combo,mul(*combo))
