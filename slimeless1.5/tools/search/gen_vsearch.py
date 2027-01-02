#!/usr/bin/env python3
# vsearch.c = hsearch.c's scorer + a timetable search that recomputes the colouring after each change
s = open('hsearch.c').read()
head = s[:s.index('int main(')]
main = s[s.index('int main('):]
setup = main[:main.index('  score(&cur, &rc); best = cur;')]
extra = r'''
/* ---- colouring for the conditions of the last scored drive: weighted local search over the blocks that were in reach ---- */
typedef struct { Set s; int w, red; } Cn;   /* red: 1 needs a redstone (push), 0 needs none (retraction) */
static int repair(Cand *c) {
  static Cn cn[MN * 3]; int n = 0;
  for (int i = 0; i < nfc; i++) { int red = N[fc[i].v].id == 0, j; for (j = 0; j < n; j++) if (cn[j].red == red && !memcmp(&cn[j].s, &fc[i].s, sizeof(Set))) break;
    if (j == n) cn[n++] = (Cn){fc[i].s, 1, red}; else cn[j].w++; }
  Set all = {{0}}, cur = {{0}}; for (int i = 0; i < n; i++) for (int a = 0; a < 4; a++) all.b[a] |= cn[i].s.b[a];
  int var[256], nv = 0; for (int b = 0; b < 256; b++) if (all.b[b / 64] >> (b % 64) & 1) { var[nv++] = b; if (c->col[tagSite[b]] == 1) cur.b[b / 64] |= 1ull << (b % 64); }
  if (!nv) return 0;
  static int ww[MN * 3], sat[MN * 3];
#define HOLDS(i) ((((cn[i].s.b[0] & cur.b[0]) | (cn[i].s.b[1] & cur.b[1]) | (cn[i].s.b[2] & cur.b[2]) | (cn[i].s.b[3] & cur.b[3])) != 0) == cn[i].red)
  int cost = 0; for (int i = 0; i < n; i++) { ww[i] = cn[i].w; sat[i] = HOLDS(i); if (!sat[i]) cost += cn[i].w; }
  Set best = cur; int bc = cost;
  for (int f = 0; f < 600 && bc > 0; f++) {
    int bad[MN * 3], nb = 0; for (int i = 0; i < n; i++) if (!sat[i]) bad[nb++] = i;
    if (!nb) break;
    int k = bad[rnd(nb)], pick = -1, bd = 1 << 30;
    for (int b = 0; b < 256; b++) { if (!(cn[k].s.b[b / 64] >> (b % 64) & 1)) continue;
      cur.b[b / 64] ^= 1ull << (b % 64); int d = 0; for (int i = 0; i < n; i++) if (cn[i].s.b[b / 64] >> (b % 64) & 1) d += ww[i] * (!HOLDS(i) - !sat[i]); cur.b[b / 64] ^= 1ull << (b % 64);
      if (d < bd || (d == bd && rnd(2))) { bd = d; pick = b; } }
    if (pick < 0) { ww[k]++; continue; }
    if (rnd(20) == 0) pick = var[rnd(nv)];
    cur.b[pick / 64] ^= 1ull << (pick % 64);
    for (int i = 0; i < n; i++) if (cn[i].s.b[pick / 64] >> (pick % 64) & 1) { int h = HOLDS(i); if (h != sat[i]) { cost += h ? -cn[i].w : cn[i].w; sat[i] = h; } }
    ww[k]++;
    if (cost < bc) { bc = cost; best = cur; }
  }
  int changed = 0; for (int a = 0; a < nv; a++) { int b = var[a]; uint8_t v = (uint8_t)(best.b[b / 64] >> (b % 64) & 1); if (c->col[tagSite[b]] != v) { c->col[tagSite[b]] = v; changed++; } }
  return changed;
}
/* score, then try the recomputed colouring and keep whichever is better */
static void evaluate(Cand *c, Score *r) {
  static Score r2; static Cand c2;
  FEAS = 1; score(c, r); FEAS = 0;
  if (r->total >= 1000000) return;
  c2 = *c; if (!repair(&c2)) return;
  score(&c2, &r2); if (r2.total <= r->total) { *c = c2; *r = r2; }
}
static void mutate(Cand *c, const Score *rc, int ncargo) {
  static Ev tmp[(K + PRE) * MN];
  int kind = rnd(20), v = rnd(nn);
  if (rnd(3)) for (int a = 0; a < 60; a++) { int u = rnd(nn); if (rc->bp[u] || rc->bt[u]) { v = u; break; } }
  if (rnd(2)) {   /* a neighbour of it: strokes that share its power cells or hold it */
    for (int a = 0; a < 60; a++) { int u = rnd(nn); if (abs(N[u].x - N[v].x) + abs(N[u].y - N[v].y) + abs(N[u].z - N[v].z) <= 3) { v = u; break; } } }
  if (kind < 4) c->dl[v] = (int8_t)(c->dl[v] + (rnd(2) ? 1 : -1));
  else if (kind < 6) c->dl[v] = (int8_t)(c->dl[v] + (rnd(2) ? 2 : -2));
  else if (kind < 12) {   /* a stroke and what it waits for (or its neighbours), one beat earlier or later together */
    if (timetable(c, tmp) < 0) return;
    static uint8_t in[MN]; static int st[MN]; memset(in, 0, sizeof in); int n = 0, depth = 2 + rnd(10), dir = rnd(2) ? -1 : 1; in[v] = 1; st[n++] = v;
    for (int h = 0; h < n && n < depth; h++) { int w = st[h];
      for (int a = edgeFrom[w]; a < edgeFrom[w + 1]; a++) { Edge *e = &E[edgeIx[a]]; if (e->pw) continue; int u = e->u; if (!in[u] && ttime[K - 2 + (e->k < 0 ? e->k : 0)][u] == ttime[K - 2][w]) { in[u] = 1; st[n++] = u; } }
      if (rnd(2)) for (int u = 0; u < nn; u++) if (!in[u] && N[u].x == N[w].x && N[u].y == N[w].y && abs(N[u].z - N[w].z) <= 1 && rnd(3) == 0) { in[u] = 1; st[n++] = u; } }
    for (int h = 0; h < n; h++) c->dl[st[h]] = (int8_t)(c->dl[st[h]] + dir);
  }
  else if (kind < 14) c->pr[v] = (int8_t)(rnd(5) - 2);
  else {   /* colours and blocks, as hsearch: they decide triggers and unwanted events, which the recomputation does not see */
    int a = rnd(ncargo);
    if (rnd(2)) for (int tr = 0; tr < 200; tr++) { int b = rnd(nc); if (abs(cx[b] - N[v].x) <= 2 && abs(cy[b] - N[v].y) <= 2 && abs(cz[b] - (N[v].z + 2)) <= 3) { a = b; break; } }
    c->col[a] = a < ncargo && rnd(3) && c->col[a] < 2 ? (uint8_t)(c->col[a] ^ 1) : (uint8_t)((c->col[a] + 1 + rnd(2)) % 3); }
  for (int u = 0; u < nn; u++) { if (c->dl[u] > 12) c->dl[u] = 12; if (c->dl[u] < -12) c->dl[u] = -12; }
}
'''
loop = r'''  score(&cur, &rc); int plain = rc.total; evaluate(&cur, &rc); best = cur; rb = rc;
  FEAS = 1; score(&cur, &r); FEAS = 0; int tagged = r.total;
  printf("start: total %d, recoloured %d, with tags %d\n", plain, rc.total, tagged);
  save(argv[7], &best, &rb); fflush(stdout);
  if (!secs) return 0;
  time_t t0 = time(0); long it = 0, lastGain = 0; double temp = 4.0;
  while (rb.total > 0 && time(0) - t0 < secs) {
    it++; c = cur;
    int m = 1 + (rnd(5) == 0) + (rnd(12) == 0);
    for (int j = 0; j < m; j++) mutate(&c, &rc, ncargo);
    evaluate(&c, &r);
    if (r.total <= rc.total || (r.total < 1000000 && exp((rc.total - r.total) / temp) * 1000 > rnd(1000))) { cur = c; rc = r; }
    if (r.total < rb.total) { best = c; rb = r; lastGain = it; save(argv[7], &best, &rb); printf("%ld s it %ld: total %d power %d trig %d extra %d left %d\n", (long)(time(0) - t0), it, r.total, r.power, r.trig, r.extra, r.left); fflush(stdout); }
    if (!(it & 511)) temp = temp > 0.6 ? temp * 0.96 : 5.0;
    if (it - lastGain > 40000) { cur = best; rc = rb; lastGain = it; temp = 5.0; }
  }
  printf("done: %ld iterations in %ld s, best %d\n", it, (long)(time(0) - t0), rb.total);
  return 0;
}
'''
open('vsearch.c', 'w').write(head + extra + setup + loop)
