"""ADR 6469's fit: a compute frame's wall against edges of its longest tile, edge-rows, cells.

python3 -I tools/compute-price-fit.py radv.tsv  (the tab-separated lines compute_price prints; rows with no edges, a fill the lane did not take, are dropped)
Weighted by 1/time, so a residual is a share of the frame it is about.
"""
import sys, csv
import numpy as np

rows = []
for path in sys.argv[1:]:
    with open(path) as f:
        for r in csv.DictReader(f, delimiter='\t'):
            if int(r['edges']) == 0:
                continue  # a fill the lane did not take (the winding question declined it)
            rows.append(r)

def features(r):
    e, fills, h = int(r['edges']), int(r['fills']), int(r['rows'])
    e_tile = e / fills
    # The edges that cross one row of the tile, on average: a star's edges span (outer - inner)
    # * 2/pi = 127 of its 501 rows; a ring's, an ellipse's and an arch's cross a row twice.
    crossing = e_tile * 127.3 / 501 if r['series'] == 'star' else 2.0
    return [1.0, e_tile, e_tile * h, int(r['texels']), crossing]

names = ['frame_ms', 'tile_edge_us', 'edge_row_ns', 'cell_ns', 'row_crossing_us']
scale = [1.0, 1e3, 1e6, 1e6, 1e3]  # ms per unit -> the unit printed
X = np.array([features(r) for r in rows])
y = np.array([float(r['wall_ms']) for r in rows])
w = 1.0 / y
for label, cols in (('edges, edge-rows, cells', [0, 1, 2, 3]), ('and crossings a row', [0, 1, 2, 3, 4])):
    A = X[:, cols] * w[:, None]
    coef, *_ = np.linalg.lstsq(A, y * w, rcond=None)
    pred = X[:, cols] @ coef
    print(f'== {label}: ' + ', '.join(f'{names[c]} {coef[i] * scale[c]:.4g}' for i, c in enumerate(cols)))
    worst = 0.0
    by_series = {}
    for r, p, m in zip(rows, pred, y):
        rel = (m - p) / m
        worst = max(worst, abs(rel))
        by_series.setdefault(r['series'], []).append(100 * rel)
    for series, rels in by_series.items():
        print(f"  {series:7} residuals " + ' '.join(f'{x:+.0f}' for x in rels) + ' %')
    print(f'  worst residual {100 * worst:.1f} %, rms {100 * np.sqrt(np.mean(((y - pred) / y) ** 2)):.1f} %')
