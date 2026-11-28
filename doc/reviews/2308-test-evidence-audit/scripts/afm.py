import re,sys
root=sys.argv[1]
src=open(root+'/crates/pdf-font/src/standard_metrics.rs').read()
tables={}
for m in re.finditer(r'static (\w+)_WIDTHS: \[\(&str, u16\); \d+\] = \[(.*?)\];',src,re.S):
    tables[m.group(1)]=dict((a,int(b)) for a,b in re.findall(r'\("([^"]+)",\s*(\d+)\)',m.group(2)))
afm={'HELVETICA':'Helvetica','HELVETICABOLD':'Helvetica-Bold','HELVETICAOBLIQUE':'Helvetica-Oblique','HELVETICABOLDOBLIQUE':'Helvetica-BoldOblique','TIMESROMAN':'Times-Roman','TIMESBOLD':'Times-Bold','TIMESITALIC':'Times-Italic','TIMESBOLDITALIC':'Times-BoldItalic','SYMBOL':'Symbol','ZAPFDINGBATS':'ZapfDingbats','COURIER':'Courier'}
for t,f in afm.items():
    if t not in tables: print('no table',t); continue
    a={}
    for l in open(f'{root}/data/standard-fonts/afm/{f}.afm',errors='replace'):
        m=re.match(r'C (-?\d+) ; WX (\d+) ; N (\S+)',l)
        if m: a[m.group(3)]=int(m.group(2))
    T=tables[t]
    diff=[(n,T.get(n),a.get(n)) for n in set(T)|set(a) if T.get(n)!=a.get(n)]
    print(t,len(T),'afm',len(a),'differ',len(diff),sorted(diff)[:8])
print(sorted(tables))
