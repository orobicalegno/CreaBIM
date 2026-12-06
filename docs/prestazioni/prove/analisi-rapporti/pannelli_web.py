"""I pannelli web (menu, barre, finestre) in un rapporto di diagnostica,
dalla tabella dei fotogrammi.

Per tutti i formati (1-4):
- i fotogrammi senza input sulla finestra di Volumen, divisi in "raffiche"
  (fotogrammi a meno di 250 ms l'uno dall'altro);
- "Menu e barre" [web_panels] per fotogramma, con e senza input.

Solo formato 4 (colonne "causa" e "latenze_pagina_ms", sezioni "web: ..."
e conteggi "web# ..."):
- ogni parte (tempo, CPU, attesa = tempo - CPU);
- i conteggi (messaggi per tipo, invii, invii identici saltati,
  ridimensionamenti);
- la causa di ogni fotogramma;
- le latenze misurate nelle pagine.

Uso: python3 pannelli_web.py rapporto.txt [...]"""
import sys
import statistics as st


def pct(v, q):
    v = sorted(v)
    return v[min(len(v) - 1, int(round((len(v) - 1) * q)))]


def spread(v):
    if not v:
        return "nessun dato"
    return "mediana %.1f p95 %.1f max %.1f (%d)" % (st.median(v), pct(v, .95), max(v), len(v))


def read(path):
    fmt, rows, on = 1, [], False
    for l in open(path, encoding="utf-8"):
        if l.startswith("Formato del rapporto:"):
            fmt = int(l.split(":")[1])
        if l.startswith("[Fotogrammi]"):
            on = True
            continue
        if not on or not l.strip():
            continue
        c = l.rstrip("\n").split(";")
        secs = {}
        for s in c[9].split("|"):
            if "=" in s:
                k, v = s.rsplit("=", 1)
                ms, _, n = v.partition("x")
                secs[k] = (float(ms), int(n or 1))
        rows.append(dict(
            t=float(c[0]), iv=float(c[1]) if c[1] else None, ev=int(c[4]), s=secs,
            cause=c[14] if len(c) > 14 else None, page=c[15] if len(c) > 15 else "",
        ))
    return fmt, rows


for path in sys.argv[1:]:
    fmt, rows = read(path)
    print("== %s (formato %d, %d fotogrammi)" % (path.split("/")[-1], fmt, len(rows)))
    web = lambda r: r["s"].get("web_panels", (None,))[0]
    for name, sel in (("con input", lambda r: r["ev"] > 0), ("senza input", lambda r: r["ev"] == 0)):
        v = [web(r) for r in rows if sel(r) and web(r) is not None]
        print("Menu e barre, fotogrammi %s: %s ms" % (name, spread(v)))
    # raffiche di fotogrammi senza input, a meno di 250 ms l'uno dall'altro
    bursts, cur = [], []
    for r in rows:
        if r["ev"] == 0 and r["iv"] is not None and r["iv"] < 250:
            cur.append(r)
        else:
            if len(cur) >= 5:
                bursts.append(cur)
            cur = [r] if r["ev"] == 0 else []
    if len(cur) >= 5:
        bursts.append(cur)
    for b in bursts:
        dur = b[-1]["t"] - b[0]["t"]
        v = [web(r) for r in b if web(r) is not None]
        print("  raffica senza input da %.1f s: %d fotogrammi in %.1f s (%.0f al secondo); Menu e barre %s ms"
              % (b[0]["t"], len(b), dur, (len(b) - 1) / dur if dur > 0 else 0, spread(v)))
    if fmt < 4:
        print("  (formato %d: parti, conteggi e cause dei pannelli web non registrati)" % fmt)
        continue
    # "web: covered" is the time told apart into parts (no CPU of its own)
    parts = sorted({k for r in rows for k in r["s"] if k.startswith("web: ") and not k.endswith(" cpu") and k != "web: covered"})
    for p in parts:
        wall = [r["s"][p][0] for r in rows if p in r["s"]]
        cpu = [r["s"][p + " cpu"][0] for r in rows if p + " cpu" in r["s"]]
        print("%-16s in %4d fotogrammi; per fotogramma %s ms; totale %.1f ms, CPU %.1f, attesa %.1f"
              % (p, len(wall), spread(wall), sum(wall), sum(cpu), max(0.0, sum(wall) - sum(cpu))))
    # runs of "size" messages: frames with one, less than 100 ms apart
    runs, cur, last = [], [], None
    for r in rows:
        k = r["s"].get("web# recv size", (0, 0))[1]
        if k:
            if last is not None and r["t"] - last > 0.1 and cur:
                runs.append(cur)
                cur = []
            cur.append((r["t"], k))
            last = r["t"]
    if cur:
        runs.append(cur)
    if runs:
        lens = [sum(k for _, k in x) for x in runs]
        print("Raffiche di richieste di misura: %d; richieste per raffica %s; durate %s s"
              % (len(runs), lens, [round(x[-1][0] - x[0][0], 2) for x in runs]))
    counts = {}
    for r in rows:
        for k, (_, n) in r["s"].items():
            if k.startswith("web#"):
                counts[k] = counts.get(k, 0) + n
    for k in sorted(counts):
        print("  %-24s %d" % (k, counts[k]))
    causes = {}
    for r in rows:
        first = (r["cause"] or "").split("+")[0].split(":")[0]
        causes[first] = causes.get(first, 0) + 1
    print("Causa (prima voce della colonna):", ", ".join("%s %d" % kv for kv in sorted(causes.items(), key=lambda x: -x[1])))
    local, rnd = [], {}
    for r in rows:
        w = r["page"].split()
        for k, v in zip(w[::2], w[1::2]):
            if k == "locale":
                local.append(float(v))
            else:
                rnd.setdefault(k, []).append(float(v))
    print("Pagina, input -> fotogramma: %s ms" % spread(local))
    for k in sorted(rnd):
        print("Pagina, andata e ritorno dopo %s: %s ms" % (k, spread(rnd[k])))
