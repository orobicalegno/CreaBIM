"""Il trascinamento di Sposta in un rapporto di formato 2: solo i
fotogrammi in fase "trascinamento" con il comando Move (esclude lo stato
"Sposta pronto, attende una vista", che il formato 2 conta per errore
come trascinamento), FPS reali, latenza interna col mouse in movimento e
le sezioni.
Uso: python3 trascinamento_di_sposta.py rapporto.txt [...]"""
import sys, statistics as st
def pct(v,q):
    v=sorted(v); return v[min(len(v)-1,int(round((len(v)-1)*q)))]
for p in sys.argv[1:]:
    rows=[]; on=False
    for l in open(p,encoding='utf-8'):
        if l.startswith('[Fotogrammi]'): on=True; continue
        if not on or not l.strip(): continue
        c=l.rstrip('\n').split(';')
        secs={}
        for s in c[9].split('|'):
            if '=' in s:
                k,v=s.rsplit('=',1); secs[k]=float(v.split('x')[0])
        rows.append(dict(t=float(c[0]),iv=float(c[1]) if c[1] else None,cpu=float(c[3]) if c[3] else None,ptr=c[5]=='1',fase=c[10],osnap=c[11],sel=c[12],cmd=c[13],s=secs))
    d=[r for r in rows if r['fase']=='trascinamento' and r['cmd']=='Move']
    runs=[];prev=None
    for i,r in enumerate(rows):
        ok = r['fase']=='trascinamento' and r['cmd']=='Move'
        if ok and prev is not None and prev==i-1: runs[-1].append(r)
        elif ok: runs.append([r])
        if ok: prev=i
    fps=sum(len(x)-1 for x in runs)/sum(x[-1]['t']-x[0]['t'] for x in runs)
    m=[r for r in d if r['ptr']]
    cpu=[r['cpu'] for r in m if r['cpu']]
    def sec(k):
        v=[r['s'][k] for r in m if k in r['s']]; return st.median(v) if v else 0
    right=[r['s']['frame: properties on']-r['s']['frame: areas on'] for r in m if 'frame: properties on' in r['s'] and 'frame: areas on' in r['s']]
    print("%s: sel %s osnap %s | trascinamento %d fotogrammi, FPS reali %.1f | latenza interna (mouse in movimento) mediana %.1f p95 %.1f p99 %.1f max %.1f"%(p.split('/')[-1],d[0]['sel'],d[0]['osnap'],len(d),fps,st.median(cpu),pct(cpu,.95),pct(cpu,.99),max(cpu)))
    print("   frame %.1f | colonna destra %.1f | vista 2D %.1f | pianta ricostruita %.1f | esclusione snap %.2f | ricerca snap %.2f | modifica %.2f | pannelli web %.1f | colonna sinistra %.1f | properties %.2f"%(sec('frame'),st.median(right),sec('planview::show'),sec('drawing_live: build here'),sec('snap exclusion'),sec('plan snaps: guided'),sec('edit: model update'),sec('web_panels'),sec('left_state'),sec('properties')))
