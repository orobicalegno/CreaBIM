"""Confronta due CSV dei banchi (esegui-banchi.sh), riga per riga, per
scenario e snap: mediana prima e dopo, rapporto, e le sezioni.
Uso: python3 confronta-banchi.py prima.csv dopo.csv"""
import csv, sys

def load(p):
    """The rows by (scenario, snaps). A scenario's name can hold commas
    (the CSV does not quote it): the other columns are counted from the
    ends of the line."""
    rows = {}
    lines = open(p, encoding='utf-8').read().splitlines()
    head = lines[0].split(',')
    after = len(head) - head.index('scenario') - 1
    for line in lines[1:]:
        f = line.split(',')
        if len(f) < len(head):
            continue
        r = dict(zip(head[-after:], f[-after:]))
        r['commit'] = f[0]
        r['scenario'] = ','.join(f[1:len(f) - after])
        rows[(r['scenario'], r['snaps'])] = r
    return rows

a, b = load(sys.argv[1]), load(sys.argv[2])
cols = ['snap_exclusion_ms', 'snap_search_ms', 'plan_rebuild_ms', 'edit_ms', 'plan_view_ms', 'right_column_ms']
print('| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |')
print('|---|---|---|---|---|---|---|---|---|')
for k, r in a.items():
    if k not in b:
        continue
    s = b[k]
    p, d = float(r['p50_ms']), float(s['p50_ms'])
    def pair(c):
        return '%.2f → %.2f' % (float(r[c]), float(s[c])) if c in r and c in s else '-'
    print('| %s | %s | %s | %s | %.2f | %.2f | ×%.1f | %s | %s |' % (
        k[0], 'sì' if k[1] == 'true' else 'no', r['elements'], r['selected'],
        p, d, p / d if d > 0 else 0, pair('snap_exclusion_ms'), pair('right_column_ms')))
