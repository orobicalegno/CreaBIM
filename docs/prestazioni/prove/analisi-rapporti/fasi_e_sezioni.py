import sys,statistics as st
def load(p):
    rows=[];on=False
    for l in open(p,encoding='utf-8'):
        if l.startswith('[Fotogrammi]'): on=True; continue
        if not on or not l.strip(): continue
        c=l.rstrip('\n').split(';')
        secs={}
        for s in c[9].split('|'):
            if '=' in s:
                k,v=s.rsplit('=',1); ms,n=v.split('x'); secs[k]=(float(ms),int(n))
        f=lambda x: float(x) if x else None
        rows.append(dict(t=float(c[0]),iv=f(c[1]),ui=f(c[2]),cpu=f(c[3]),ev=int(c[4]),ptr=int(c[5]),btn=int(c[6]),work=int(c[7]),mc=int(c[8]),s=secs))
    return rows
def pct(v,q):
    v=sorted(v); return v[min(len(v)-1,int(q*len(v)))] if v else None
def sp(v): return "n=%d med %.2f p95 %.2f max %.2f"%(len(v),st.median(v),pct(v,.95),max(v)) if v else "n=0"
for p in sys.argv[1:]:
    R=load(p); print("=====",p.split('/')[-1][9:])
    t0=R[0]['t']
    # phases
    def ph(r):
        live='drawing_live: build here' in r['s']; ed='edit: model update' in r['s']
        if ed or live or r['mc']:
            return 'move-ptr' if r['ptr'] else 'move-still'
        return 'other-ptr' if r['ptr'] else 'other-still'
    from collections import Counter,OrderedDict
    cnt=Counter(ph(r) for r in R); print(cnt)
    # timeline segments
    seg=[];cur=None
    for r in R:
        k=('mv' if ph(r).startswith('move') else 'ot')
        if k!=cur: seg.append([k,r['t']-t0,r['t']-t0,0]); cur=k
        seg[-1][2]=r['t']-t0; seg[-1][3]+=1
    print("segmenti:",[(a,round(b,2),round(c,2),n) for a,b,c,n in seg][:20], len(seg))
    for k in ['move-ptr','move-still','other-ptr','other-still']:
        X=[r for r in R if ph(r)==k]
        if not X: continue
        print(k, "cpu",sp([r['cpu'] for r in X if r['cpu'] is not None]),"| iv",sp([r['iv'] for r in X if r['iv'] and r['iv']<250]))
        for s in ['edit: model update','drawing_live: build here','snap exclusion','plan snaps: guided','frame: properties on','web_panels','left_state','properties','show_plan','planview::show','frame']:
            v=[r['s'][s][0] for r in X if s in r['s']]
            if v: print("   %-28s %s"%(s,sp(v)))
    # still frames with model changed: events?
    still=[r for r in R if r['mc'] and not r['ptr']]
    print("model changed & ptr still:",len(still),"ev distr",Counter(r['ev'] for r in still),"btn",Counter(r['btn'] for r in still))
    # runs of still frames
    runs=[];n=0
    for r in R:
        if r['mc'] and not r['ptr']: n+=1
        else:
            if n: runs.append(n)
            n=0
    print("lunghezze delle serie di fotogrammi fermi con modello cambiato:",Counter(runs).most_common(10))
    allsec=Counter()
    for r in R:
        for k in r['s']: allsec[k]+=1
    print("sezioni:",allsec.most_common())
