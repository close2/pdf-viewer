import json,sys,glob,os,re,collections
PATS={'round-rules':r'round-rules\.md','round-habits':r'round-habits\.md','brief':r'round-26\d\d-brief\.md','round.sh':r'tools/round\.sh',
'todo02':r'todo/02-every-round','environment':r'doc/environment\.md','traps-every':r'traps/every-round','habits-every':r'habits/every-round',
'HANDOVER':r'HANDOVER\.md','CLAUDE.md':r'CLAUDE\.md','state-of-play':r'state-of-play','ledger.toml':r'ledger\.toml','traps-other':r'doc/traps/(?!every)','habits-other':r'doc/habits/(?!every)',
'wait.sh':r'tools/wait\.sh','cargo':r'\bcargo (test|nextest|clippy|build|fmt|doc|check)','recheck':r'recheck','msg':r'msg-\d+\.txt'}
tot=collections.Counter(); calls=collections.Counter(); n=0; first=[]; ctx_at=collections.defaultdict(list)
for f in sorted(glob.glob(sys.argv[1]+'/*.jsonl')):
    n+=1; pend={}; req=0; firstdone=False
    for line in open(f):
        try: o=json.loads(line)
        except: continue
        m=o.get('message') or {}
        if o.get('type')=='assistant':
            u=m.get('usage') or {}
            if u and not firstdone:
                first.append(u.get('input_tokens',0)+u.get('cache_read_input_tokens',0)+u.get('cache_creation_input_tokens',0)); firstdone=True
            for c in m.get('content') or []:
                if isinstance(c,dict) and c.get('type')=='tool_use':
                    s=json.dumps(c.get('input'))
                    keys=[k for k,p in PATS.items() if re.search(p,s)]
                    pend[c['id']]=keys
        elif o.get('type')=='user':
            for c in m.get('content') or [] if isinstance(m.get('content'),list) else []:
                if isinstance(c,dict) and c.get('type')=='tool_result':
                    ks=pend.get(c.get('tool_use_id'),[])
                    cc=c.get('content'); L=len(json.dumps(cc)) if not isinstance(cc,str) else len(cc)
                    for k in ks: tot[k]+=L; calls[k]+=1
print('transcripts',n,'first-request context median',sorted(first)[len(first)//2],'min',min(first),'max',max(first))
for k,v in tot.most_common(): print(f'{k:14} calls/round {calls[k]/n:6.1f}  chars/round {v/n:9.0f}')
