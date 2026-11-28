# Round 2311 recomputations, each from the clause named beside it.
import math
# render-cpu transfer_edge.rs: half-covered edge (rect right edge x=12.5, column 12), grey 0.25 over white, §11.3.3 normal compositing
c=0.5; plain=c*0.25+(1-c)*1.0; print('transfer_edge control', plain, round(plain*255))
# pdf-render blending.rs: half registration black averaged over the 16 corners (table), vs §10.4.2.5
reds=[255,0,236,46,255,0,237,54,35,0,36,0,28,0,34,0]
print('cube average red (table, 0.5 each axis)', sum(reds)/16)
C=M=Y=K=0.5; print('§10.4.2.5 red at 0.5^4', 255*(1-min(1,C+K)))
print('§10.4.2.5 cyan corner', [255*(1-min(1,v+0)) for v in (1,0,0)])
# pdf-render paint.rs: one black row in eleven, area average (ADR 0025 choice)
print('area mean 10/11 white', 255*10/11)
# pdf-font cmap.rs: <8140> <817E> 633
print('greatest selector', 633+0x817E-0x8140)
# pdf-font encoding.rs: WinAnsi codes 32..255 all encoded (note 3 bullets the six unused)
print('WinAnsi encoded', 256-32, 'body', 224-6-2)
# pdf-render shading.rs: r(s)=20+20s = 200 -> s
print('radial s', (200-20)/20)
# pdf-archive interaction.rs: annotation flags
print('flags', 1+2+32+256)
# pdf-model variable_text LINE_HEIGHT on 12pt
print('13/12 of 12pt', 13/12*12)
# render-cpu fill_rules.rs nested square 80x80
print('square area', 80*80, 'tolerance 40 =', 40/6400)
# render-cpu stroke_wider_than_its_curve: disk r=20
print('disk', math.pi*400)
# pdf-model pattern_tint_context.rs: CMYK(.6,.4,.2,.6) through the 16-corner table, multilinear
CORNERS=[[255,255,255],[0,173,239],[236,0,140],[46,49,146],[255,242,0],[0,166,80],[237,28,36],[54,54,57],
         [35,31,32],[0,15,36],[36,0,0],[0,0,2],[28,26,0],[0,19,0],[34,0,0],[0,0,0]]
def press(c,m,y,k):
    out=[0.0]*3
    for i,corner in enumerate(CORNERS):
        w=1.0
        for bit,v in enumerate((c,m,y,k)):
            w*= v if (i>>bit)&1 else 1-v
        for ch in range(3): out[ch]+=w*corner[ch]
    return out
print('press(.6,.4,.2,.6)', [round(v,2) for v in press(.6,.4,.2,.6)])
print('press(.8,.6,.4,0)', [round(v,2) for v in press(.8,.6,.4,0)])
