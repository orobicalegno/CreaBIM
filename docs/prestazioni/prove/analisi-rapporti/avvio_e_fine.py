import sys
exec(open(__import__('os').path.join(__import__('os').path.dirname(__file__),'fasi_e_sezioni.py')).read().split('for p in sys.argv')[0])
for p in sys.argv[1:]:
    R=load(p); t0=R[0]['t']; print("=====",p.split('/')[-1][9:])
    mv=[i for i,r in enumerate(R) if 'edit: model update' in r['s']]
    a,b=mv[0],mv[-1]
    def show(i,tag=""):
        r=R[i]; print("  %s t=%.3f iv=%s cpu=%s ev=%d ptr=%d btn=%d mc=%d frame=%.2f %s"%(tag,r['t']-t0,r['iv'],r['cpu'],r['ev'],r['ptr'],r['btn'],r['mc'],r['s'].get('frame',(0,))[0], ' '.join(k for k in r['s'] if k in('edit: model update','drawing_live: build here','plan snaps: build','worker: drawing started'))))
    print(" avvio:"); [show(i) for i in range(max(0,a-4),a+3)]
    print(" fine:"); [show(i) for i in range(b-2,min(len(R),b+5))]
    print(" intervalli > 40 ms:")
    for i,r in enumerate(R):
        if r['iv'] and r['iv']>40: show(i,"!")
    # frames with btn
    print(" fotogrammi col tasto premuto:", sum(r['btn'] for r in R))
