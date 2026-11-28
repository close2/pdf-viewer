import re,sys,os,glob,json
import os
MD=os.environ.get('SPEC_MD','doc/md')
ERRATA=os.environ.get('ERRATA','doc/errata')
PDFA=os.environ.get('PDFA','doc/pdfa')
def norm(s):
    s=s.lower()
    s=re.sub(r'[‘’“”"\'`*_\-‐‑–—\[\]\\]','',s)
    s=re.sub(r'\s+',' ',s)
    return s.strip(' .,;:')
spec=''
import json as _j
for l in open(''+ERRATA+'/issues.jsonl'):
    spec+=' '+norm(_j.loads(l).get('body') or '')
for l in open(''+ERRATA+'/comments.jsonl'):
    spec+=' '+norm(_j.loads(l).get('body') or '')
for f in glob.glob(MD+'/**/*.md',recursive=True)+glob.glob(MD+'/rfc/*')+glob.glob(PDFA+'/*.md')+glob.glob(''+ERRATA+'/**/*.md',recursive=True):
    try:
        t=open(f,errors='replace').read()
    except IsADirectoryError: continue
    t='\n'.join(l for l in t.split('\n') if not l.startswith('![Image]'))
    spec+=' '+norm(t)
root=sys.argv[1]; crates=sys.argv[2:]
out=[]
for c in crates:
    for f in glob.glob(f'{root}/crates/{c}/**/*.rs',recursive=True):
        lines=open(f).read().split('\n')
        # A module file a parent includes with `#[cfg(test)] mod tests;` (src/**/tests.rs,
        # *_tests.rs) carries no #[cfg(test)] line of its own; 2308's and 2311's sweep skipped it.
        base=os.path.basename(f)
        intest='/tests/' in f or base=='tests.rs' or base.endswith('_tests.rs') or '/tests/' in f.replace('/src/','/')
        start=0
        if not intest:
            idx=[i for i,l in enumerate(lines) if re.match(r'\s*#\[cfg\(test\)\]',l)]
            if not idx: continue
            start=idx[0]
        # group consecutive comment lines
        i=start
        while i<len(lines):
            m=re.match(r'\s*//[/!]?\s?(.*)',lines[i])
            if not m: i+=1; continue
            j=i; buf=[]
            while j<len(lines):
                m=re.match(r'\s*//[/!]?\s?(.*)',lines[j])
                if not m: break
                buf.append((j+1,m.group(1))); j+=1
            # blockquotes
            bq=[];bstart=None
            for ln,t in buf+[(0,'')]:
                if t.startswith('>'):
                    if bstart is None: bstart=ln
                    bq.append(t[1:].strip())
                else:
                    if bq:
                        q=' '.join(bq); 
                        if len(q.split())>=5: out.append((f,bstart,'block',q))
                    bq=[];bstart=None
            text=' '.join(t for _,t in buf if not t.startswith('>'))
            for m in re.finditer(r'"([^"]{20,600})"|“([^”]{20,600})”',text):
                q=m.group(1) or m.group(2)
                if len(q.split())>=5: out.append((f,buf[0][0],'inline',q))
            i=j
miss=[]
for f,ln,k,q in out:
    parts=[p for p in re.split(r'\s*(?:…|\.\.\.|\[\.\.\.\])\s*',q) if len(p.split())>=3]
    if not parts: continue
    bad=[p for p in parts if norm(p) not in spec]
    if bad: miss.append({'file':f.replace(root+'/',''),'line':ln,'kind':k,'quote':q,'unmatched':bad})
print(len(out),'quotations;',len(miss),'unmatched',file=sys.stderr)
json.dump(miss,sys.stdout,indent=1,ensure_ascii=False)
