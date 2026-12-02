"""Il trascinamento di Sposta in un rapporto di formato 2 o 3, isolato:
solo i fotogrammi in fase "trascinamento", comando Move, col numero di
elementi selezionati più frequente durante il trascinamento (selezione
costante). FPS reali sui tratti continui, tempo tra fotogrammi, latenza
interna col mouse in movimento e le sezioni.
Uso: python3 -I trascinamento_a_selezione_costante.py rapporto.txt [...]"""
import os, sys, statistics as st
from collections import Counter


def pct(v, q):
    v = sorted(v)
    return v[min(len(v) - 1, int(round((len(v) - 1) * q)))]


def load(p):
    rows, on = [], False
    for l in open(p, encoding='utf-8'):
        if l.startswith('[Fotogrammi]'):
            on = True
            continue
        if not on or not l.strip():
            continue
        c = l.rstrip('\n').split(';')
        secs = {}
        for s in c[9].split('|'):
            if '=' in s:
                k, v = s.rsplit('=', 1)
                secs[k] = float(v.split('x')[0])
        rows.append(dict(t=float(c[0]), iv=float(c[1]) if c[1] else None,
                         cpu=float(c[3]) if c[3] else None, ev=int(c[4]),
                         ptr=c[5] == '1', mc=c[8] == '1', s=secs, fase=c[10],
                         osnap=c[11], sel=c[12], cmd=c[13]))
    return rows


for p in sys.argv[1:]:
    rows = load(p)
    drag = [r for r in rows if r['fase'] == 'trascinamento' and r['cmd'] == 'Move']
    sel = Counter(r['sel'] for r in drag).most_common(1)[0][0]
    ok = lambda r: r['fase'] == 'trascinamento' and r['cmd'] == 'Move' and r['sel'] == sel
    runs, prev = [], None
    for i, r in enumerate(rows):
        if ok(r):
            if prev == i - 1:
                runs[-1].append(r)
            else:
                runs.append([r])
            prev = i
    d = [r for r in rows if ok(r)]
    span = sum(x[-1]['t'] - x[0]['t'] for x in runs)
    fps = sum(len(x) - 1 for x in runs) / span if span else 0
    iv = [r['iv'] for x in runs for r in x[1:] if r['iv']]
    m = [r for r in d if r['ptr']]
    cpu = [r['cpu'] for r in m if r['cpu']]
    still = [r for r in d if not r['ptr'] and r['ev'] == 0]
    still_mc = sum(1 for r in still if r['mc'])

    def sec(k):
        v = [r['s'][k] for r in m if k in r['s']]
        return st.median(v) if v else 0

    right = [r['s']['frame: properties on'] - r['s']['frame: areas on'] for r in m
             if 'frame: properties on' in r['s'] and 'frame: areas on' in r['s']]
    print("%s: selezionati %s, OSNAP %s | trascinamento a selezione costante: %d fotogrammi in %d tratti, %.1f s, FPS reali %.1f | tempo tra fotogrammi mediana %.1f ms | latenza interna col mouse in movimento mediana %.1f p95 %.1f p99 %.1f max %.1f | fotogrammi senza input %d, di cui col modello cambiato %d" % (
        os.path.basename(p), sel, d[0]['osnap'], len(d), len(runs), span, fps, st.median(iv),
        st.median(cpu), pct(cpu, .95), pct(cpu, .99), max(cpu), len(still), still_mc))
    print("   interfaccia %.1f | vista 2D %.1f (ricerca snap %.2f, esclusione %.2f) | pianta ricostruita %.1f | modifica %.2f | colonna destra %.1f | menu e barre %.1f (colonna sinistra %.1f) | proprietà %.2f" % (
        sec('frame'), sec('planview::show'), sec('plan snaps: guided'), sec('snap exclusion'),
        sec('drawing_live: build here'), sec('edit: model update'), st.median(right) if right else 0,
        sec('web_panels'), sec('left_state'), sec('properties')))
