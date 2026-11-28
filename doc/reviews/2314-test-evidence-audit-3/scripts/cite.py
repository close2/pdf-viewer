import re,sys,glob,json,collections
root=sys.argv[1]
CITE=re.compile(r'§|ISO|Table \d|Annex [A-Z]|clause|RFC ?\d|T\.\d|ICC|PLRM|PostScript|Technical Note|TN ?\d|Adobe|XFA|IEC|ITU|Unicode|OpenType|TrueType spec|CFF|Type 1 Font Format|ETSI|ADR \d')
OTHER=re.compile(r'poppler|mupdf|mutool|pdf\.?js|pdfium|ghostscript|\bgs\b|acrobat|verapdf|qpdf|pdfbox|xpdf|lcms|freetype|harfbuzz|skia|cairo',re.I)
res={}
for c in sys.argv[2:]:
    rows=[]
    for f in sorted(glob.glob(f'{root}/crates/{c}/**/*.rs',recursive=True)):
        L=open(f).read().split('\n')
        for i,l in enumerate(L):
            if re.match(r'\s*#\[test\]',l):
                # preceding comment block
                j=i-1
                while j>=0 and (L[j].strip().startswith('//') or L[j].strip().startswith('#[')): j-=1
                doc='\n'.join(L[j+1:i])
                # body until next #[test] or 80 lines
                k=i+1; depth=0; started=False; body=[]
                while k<len(L) and k<i+400:
                    body.append(L[k]); depth+=L[k].count('{')-L[k].count('}')
                    if '{' in L[k]: started=True
                    if started and depth<=0: break
                    k+=1
                b='\n'.join(body)
                name=re.search(r'fn (\w+)',b); name=name.group(1) if name else '?'
                rows.append(dict(file=f.replace(root+'/',''),line=i+2,name=name,cited=bool(CITE.search(doc+b)),other=bool(OTHER.search(doc+b)),asserts=len(re.findall(r'assert',b)),ignored='#[ignore' in doc))
    res[c]=rows
    n=len(rows); u=sum(not r['cited'] for r in rows); o=sum(r['other'] for r in rows); z=sum(r['asserts']==0 for r in rows)
    print(f'{c}: {n} tests, {u} with no citation, {o} naming another implementation, {z} with no assert macro')
json.dump(res,open(sys.argv[0].replace('cite.py','cite.json'),'w'),indent=0)
