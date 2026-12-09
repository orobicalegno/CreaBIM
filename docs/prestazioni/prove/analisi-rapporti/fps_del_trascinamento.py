"""FPS reali del trascinamento (fotogrammi / durata) contro 1000 / mediana
degli intervalli, per ogni rapporto di diagnostica dato.
Uso: python3 fps_del_trascinamento.py rapporto.txt [...]"""
import os, sys, statistics as st
exec(open(os.path.join(os.path.dirname(__file__), 'fasi_e_sezioni.py')).read().split('for p in sys.argv')[0])
for p in sys.argv[1:]:
    R = load(p)
    drag = [r for r in R if 'edit: model update' in r['s']]
    dur = drag[-1]['t'] - drag[0]['t']
    iv = [r['iv'] for r in drag[1:] if r['iv']]
    print("%s: trascinamento %.1f s, %d fotogrammi, FPS reali %.1f, 1000/mediana %.1f, "
          "latenza interna mediana %.1f ms p95 %.1f" % (
        os.path.basename(p), dur, len(drag), (len(drag) - 1) / dur, 1000 / st.median(iv),
        st.median([r['cpu'] for r in drag if r['cpu']]),
        sorted(r['cpu'] for r in drag if r['cpu'])[int(.95 * len(drag))]))
