import sys,statistics as st
exec(open(__import__('os').path.join(__import__('os').path.dirname(__file__),'fasi_e_sezioni.py')).read().split('for p in sys.argv')[0])
for p in sys.argv[1:]:
    R=load(p); print("=====",p.split('/')[-1][29:36])
    for name,flt in [("move",lambda r:'edit: model update' in r['s'] and r['ptr']),("select",lambda r:'edit: model update' not in r['s'] and r['ptr'])]:
        X=[r for r in R if flt(r)]
        keys=[]
        for r in X:
            for k in r['s']:
                if k not in keys: keys.append(k)
        print(" --",name,len(X),"cpu",round(st.median([r['cpu'] for r in X if r['cpu']]),2),"ui",round(st.median([r['ui'] for r in X]),2))
        print("   "+" | ".join("%s %.2f"%(k,st.median([r['s'][k][0] for r in X if k in r['s']])) for k in keys))
