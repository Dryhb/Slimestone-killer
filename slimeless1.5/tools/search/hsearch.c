/* hsearch (opt.c with the score taken on the engine's real event order): local search over the glass/redstone colouring and the stroke delays of a 15gt timetable.
   The engine is moved by the timetable (as drive.c); a candidate is scored by what the real blocks would NOT do by themselves:
   power   the piston is not (un)powered by real blocks when its stroke is due
   trigger no block update queued the stroke's event by then
   extra   the real blocks queue an event that would work but is not due in that tick
   opt start push model drop seed seconds outfile [resume-file]     drop: 0 none (18gt, calibration), 1 G, 2 B, 3 both */
#include "sim.h"
#include <time.h>
#define MN 200
#define ME 1200
#define MC 900
#define PRE 2
#define K 7
#define FIRST 361
typedef struct { int x, y, z, id, ph; } Node;
typedef struct { int u, v, w, k, cut, pw; } Edge;
static Node N[MN]; static Edge E[ME]; static int nn, ne, nc; static int cx[MC], cy[MC], cz[MC], col0[MC], orig[MC][3];
/* col: 0 glass, 1 redstone, 2 nothing.  dl: stroke later/earlier than the starting timetable, in steps of 3 gt.  pr: order within a tick */
typedef struct { uint8_t col[MC]; int8_t dl[MN], pr[MN]; } Cand;
static int floorT[MN];
typedef struct { int power, trig, extra, fails, period, left, total; uint8_t bp[MN], bt[MN]; int nx; int xp[64][4]; } Score;
static int PER, DROP; static St *snap;

static void copySt(St *d, const St *s) {   /* only what is in use (no internal pointers in St) */
  memcpy(d->cell, s->cell, sizeof s->cell); memcpy(d->touched, s->touched, sizeof s->touched);
  memcpy(d->tlist, s->tlist, sizeof(s->tlist[0]) * (size_t)s->ntl); d->ntl = s->ntl; d->ox = s->ox; d->oy = s->oy; d->oz = s->oz;
  d->totalTime = s->totalTime; d->npend = d->nthis = 0; d->tickIds = s->tickIds; d->nev[0] = d->nev[1] = 0; d->evCur = 0;
  memcpy(d->tes, s->tes, sizeof(TE) * (size_t)s->ntes); d->ntes = s->ntes;
  memcpy(d->loaded, s->loaded, sizeof(s->loaded[0]) * (size_t)s->nloaded); d->nloaded = s->nloaded; d->nadded = 0; d->processing = 0; d->depth = 0;
}
static struct { Pos p; int id, eff; } seen[1024]; static int nseen;
static int wasSeen(Pos p, int id) { for (int i = 0; i < nseen; i++) if (seen[i].p == p && seen[i].id == id) return i; return -1; }
static void drain(St *s) {
  for (int c = 0; c < 2; c++) {
    for (int k = 0; k < s->nev[c]; k++) {
      BEv *e = &s->ev[c][k]; BS st = get(s, e->pos); if (!isPistonT(TY(st))) continue;
      int f = e->param & 7, want = shouldBeExtended(s, e->pos, f);
      int eff = e->id == 0 ? want && !B1(st) && canExtend(s, e->pos, f) : !want;
      int j = wasSeen(e->pos, e->id);
      if (j < 0 && nseen < 1024) { seen[nseen].p = e->pos; seen[nseen].id = e->id; seen[nseen++].eff = eff; } else if (j >= 0) seen[j].eff |= eff;
      if (e->id == 1) setMeta(s, e->pos, f | 8, 2);
    }
    s->nev[c] = 0;
  }
}
static int force(St *s, Pos p, int id) {
  BS st = get(s, p); int f = FA(st), want = shouldBeExtended(s, p, f);
  if (id == 0) {
    if (want) return eventReceived(s, p, st, 0, f);
    Pos c = -1; for (int d = 0; d < 6; d++) if (d != f && get(s, rel(p, d, 1)) == AIR) { c = rel(p, d, 1); break; }
    if (c < 0) c = rel(p, opp(f), 1);
    Cell save = *cmut(s, c); s->cell[c].bs = (BS)T_RSB; int ok = eventReceived(s, p, st, 0, f); s->cell[c] = save; return ok;
  }
  Pos cells[12]; int n = 0; Pos u = rel(p, D_UP, 1);
  if (want) {
    for (int d = 0; d < 6; d++) if (d != f && TY(get(s, rel(p, d, 1))) == T_RSB) cells[n++] = rel(p, d, 1);
    for (int d = 0; d < 6; d++) if (d != D_DOWN && TY(get(s, rel(u, d, 1))) == T_RSB) cells[n++] = rel(u, d, 1);
    if (f == D_DOWN && TY(get(s, rel(p, D_DOWN, 1))) == T_RSB) cells[n++] = rel(p, D_DOWN, 1);
    for (int i = 0; i < n; i++) s->cell[cells[i]].bs = (BS)T_GLASS;
  }
  setMeta(s, p, f, 2);
  int ok = eventReceived(s, p, get(s, p), 1, f);
  for (int i = 0; i < n; i++) if (get(s, cells[i]) == (BS)T_GLASS) s->cell[cells[i]].bs = (BS)T_RSB;
  return ok;
}
typedef struct { int t, pr, k, v; } Ev;
static int cmpEv(const void *a, const void *b) { const Ev *x = a, *y = b; return x->t != y->t ? x->t - y->t : x->pr != y->pr ? x->pr - y->pr : x->k != y->k ? x->k - y->k : x->v - y->v; }
static int edgeFrom[MN + 1], edgeIx[ME];
/* the starting timetable: as soon as the 18gt waits allow, less the dropped ones; floorT = its place in the period */
static void startTimes(void) {
  static int t[12][MN];
  for (int k = 0; k < 12; k++) for (int v = 0; v < nn; v++) {
    int best = -100000;
    for (int a = edgeFrom[v]; a < edgeFrom[v + 1]; a++) { Edge *e = &E[edgeIx[a]];
      int w = (e->cut & DROP & 3) ? 0 : e->w, ko = k + e->k;
      int tu = ko >= 0 ? t[ko][e->u] : FIRST + 18 * ko + N[e->u].ph;
      if (tu + w > best) best = tu + w; }
    if (best == -100000 || DROP == 4) best = FIRST + PER * k + N[v].ph;
    t[k][v] = best;
  }
  for (int v = 0; v < nn; v++) floorT[v] = t[11][v] - FIRST - PER * 11;
}
/* only the waits of the moving blocks themselves bind here; whether a piston is powered is what the score checks */
static int STRICT;   /* 1: the moving blocks' waits also bound (how candidates of the first runs were timed) */
static int ttime[K][MN];
static int timetable(const Cand *c, Ev *ev) {
  int (*t)[MN] = ttime;
  for (int k = 0; k < K; k++) for (int v = 0; v < nn; v++) {
    int best = FIRST + PER * k + floorT[v] + 3 * c->dl[v];
    for (int a = edgeFrom[v]; a < edgeFrom[v + 1]; a++) { Edge *e = &E[edgeIx[a]];
      if (e->pw) continue;
      int w = STRICT ? e->w : 0;   /* order only: the engine itself rejects a stroke that comes too early, and a same-tick retraction lands its block */
      int ko = k + e->k, tu = ko >= 0 ? t[ko][e->u] : FIRST + 18 * ko + N[e->u].ph;
      if (tu + w > best) best = tu + w; }
    t[k][v] = best;
  }
  for (int v = 0; v < nn; v++) if (t[K - 1][v] - t[K - 2][v] != PER || t[K - 2][v] - t[K - 3][v] != PER) return -1;
  int n = 0;
  for (int k = -PRE; k < K; k++) for (int v = 0; v < nn; v++) ev[n++] = (Ev){k >= 0 ? t[k][v] : FIRST + 18 * k + N[v].ph, k >= 0 ? c->pr[v] : 0, k, v};
  qsort(ev, (size_t)n, sizeof *ev, cmpEv);
  return n;
}
static BS bsOfCol(int c) { return c == 1 ? (BS)T_RSB : c == 0 ? (BS)T_GLASS : AIR; }
static int zlo, zhi;
/* the machine (x 0..3) at some moment, as types: used to see that it repeats one block further on */
static void layout(St *s, uint16_t *g, int shift) {
  for (int x = 0; x < 4; x++) for (int y = 8; y < 17; y++) for (int z = zlo; z < zhi; z++) {
    P3 q = {x, y, z + shift}; BS v = get(s, toIx(s, q)); *g++ = (uint16_t)(v & 0x3ff); }
}
#define NL (4 * 9 * 64)
/* periods 2..4 are scored */
#define LOK 2
#define HIK 4
/* pure_force: pistonEvent's body without its two power checks. No block is faked, so no neighbour ever sees a lent or hidden block. */
static int pure_force(St *s, Pos p, int id) {
  BS st = get(s, p); int f = FA(st), sticky = TY(st) == T_STICKY, r = 1;
  if (id == 0) { enter(s); r = tryExtend(s, p, f, sticky); if (r) setMeta(s, p, f | 8, 2); leave(s); return r; }
  setMeta(s, p, f, 2);   /* what checkForMove does when it queues a retraction */
  enter(s);
  int t1 = getTileEntity(s, rel(p, f, 1));
  if (t1 >= 0 && s->tes[t1].kind == TE_PISTON) clearPistonTE(s, t1);
  setBlockState(s, p, MOVINGB(f), 3);
  setTileEntity(s, p, newPistonTE(s, PISTONB(sticky, f, 0), f, 0, 1));
  if (sticky) {
    Pos q = rel(p, f, 2); BS qs = get(s, q); int flag = 0;
    if (TY(qs) == T_MOVING) { int t = getTileEntity(s, q); if (t >= 0 && s->tes[t].kind == TE_PISTON && s->tes[t].facing == f && s->tes[t].extending) { clearPistonTE(s, t); flag = 1; } }
    if (flag || qs == AIR || !canPush(qs, 0) || (pushReaction(qs) != PR_NORMAL && !isPistonT(TY(qs)))) { if (!flag) setBlockToAir(s, rel(p, f, 1)); }
    else { Pos h = rel(p, f, 1); setBlockState(s, h, MOVINGB(metaOf(qs)), 3); setTileEntity(s, h, newPistonTE(s, qs, f, 0, 0)); setBlockToAir(s, q); }
  } else setBlockToAir(s, rel(p, f, 1));
  leave(s);
  return r;
}
/* FEAS: at every due stroke note which blocks (tagged in the bits above 16) sit in the piston's power cells. A retraction needs them all glass,
   a push needs one redstone, so a push whose blocks are all forced to glass cannot be satisfied by any colouring of this motion. */
static int FEAS;
typedef struct { uint64_t b[4]; } Set;
static struct { int v, k; Set s; } fc[MN * 3]; static int nfc; static int tagSite[256];
static Set cellsOf(St *s, Pos p) {
  Set o = {{0}}; int f = FA(get(s, p)); Pos u = rel(p, D_UP, 1);
  for (int d = 0; d < 12; d++) { Pos q; if (d < 6) { if (d == f) continue; q = rel(p, d, 1); } else { if (d - 6 == D_DOWN) continue; q = rel(u, d - 6, 1); }
    BS b = get(s, q); if ((TY(b) == T_RSB || TY(b) == T_GLASS) && (b >> 16)) { int v = (int)(b >> 16) - 1; o.b[v / 64] |= 1ull << (v % 64); } }
  return o;
}
/* The score on the engine's own event order (after tools/agent/hyb.c): the real event queue runs, a due stroke happens where the
   wiring puts it, other effective events are dropped, and only a due stroke that nothing made happen is forced.
   power: forced without real power; trig: forced without any event; extra: undue events; fails: strokes that could not run. */
static void score(const Cand *c, Score *r) {
  static Ev ev[(K + PRE) * MN]; static char done[(K + PRE) * MN]; static Pos qp[1024]; static int qid[1024];
  memset(r, 0, sizeof *r); r->total = 1000000; memset(done, 0, sizeof done);
  int n = timetable(c, ev); if (n < 0) { r->period = 1; return; }
  St *s = ST; copySt(s, snap); now = 324; nslog = 0;
  for (int i = 0; i < nc; i++) if (c->col[i] != col0[i]) { P3 q = {cx[i], cy[i], cz[i]}; writeCell(s, toIx(s, q), bsOfCol(c->col[i])); }
  if (FEAS) { nfc = 0; int t = 0; for (int i = 0; i < nc && t < 256; i++) if (c->col[i] != 2) { P3 q = {cx[i], cy[i], cz[i]}; s->cell[toIx(s, q)].bs |= (BS)(t + 1) << 16; tagSite[t++] = i; } }
  { int code = setjmp(s->jb); if (code) { r->fails = 999; return; } }
  int lo = 1 << 30, hi = 0; for (int j = 0; j < n; j++) { if (ev[j].k == LOK && ev[j].t < lo) lo = ev[j].t; if (ev[j].k == HIK && ev[j].t > hi) hi = ev[j].t; }
  static uint16_t la[NL], lb[NL]; int A = FIRST + PER * 3 - 1, stop = hi < A + PER ? A + PER : hi, first = 0;
  while (now < stop) {
    now++; s->depth = 0; s->totalTime++; int nq = 0, win = now >= lo && now <= hi;
    while (first < n && done[first]) first++;
    for (;;) {
      while (s->nev[s->evCur] > 0) {
        int i = s->evCur; s->evCur ^= 1;
        for (int m = 0; m < s->nev[i]; m++) {
          BEv e = s->ev[i][m]; BS st = get(s, e.pos); if (TY(st) != e.blk) continue;
          P3 q = toP3(s, e.pos); if (nq < 1024) { qp[nq] = e.pos; qid[nq++] = e.id; }
          int j; for (j = first; j < n && ev[j].t <= now; j++) if (!done[j] && N[ev[j].v].id == e.id && N[ev[j].v].x == q.x && N[ev[j].v].y == q.y && N[ev[j].v].z + ev[j].k == q.z) break;
          if (j < n && ev[j].t <= now) { Set x = cellsOf(s, e.pos); if (eventReceived(s, e.pos, st, e.id, e.param)) { done[j] = 1; if (FEAS && ev[j].k >= LOK && ev[j].k <= HIK && nfc < MN * 3) { fc[nfc].v = ev[j].v; fc[nfc].k = ev[j].k; fc[nfc++].s = x; } } continue; }
          int f = e.param & 7, want = shouldBeExtended(s, e.pos, f), eff = e.id == 0 ? want && !B1(st) && canExtend(s, e.pos, f) : !want;
          if (eff) { if (win) { r->extra++; if (r->nx < 64) { r->xp[r->nx][0] = now; r->xp[r->nx][1] = q.x; r->xp[r->nx][2] = q.y; r->xp[r->nx++][3] = q.z * 2 + e.id; } }
            if (e.id == 1) setMeta(s, e.pos, f | 8, 2); continue; }
          eventReceived(s, e.pos, st, e.id, e.param);
        }
        s->nev[i] = 0;
      }
      int forced = 0;
      for (int j = first; j < n && ev[j].t <= now && !forced; j++) if (!done[j]) {
        Node *d = &N[ev[j].v]; P3 q = {d->x, d->y, d->z + ev[j].k}; Pos p = toIx(s, q); BS st = get(s, p);
        if (!isPistonT(TY(st)) || B1(st) != d->id) continue;
        int pw = shouldBeExtended(s, p, FA(st)) == (d->id == 0), had = 0; for (int m = 0; m < nq; m++) had |= qp[m] == p && qid[m] == d->id;
        Set x = cellsOf(s, p);
        if (!pure_force(s, p, d->id)) continue;
        if (FEAS && ev[j].k >= LOK && ev[j].k <= HIK && nfc < MN * 3) { fc[nfc].v = ev[j].v; fc[nfc].k = ev[j].k; fc[nfc++].s = x; }
        done[j] = 1; forced = 1;
        if (ev[j].k >= LOK && ev[j].k <= HIK) { if (!pw) { r->power++; r->bp[ev[j].v]++; } if (!had) { r->trig++; r->bt[ev[j].v]++; } }
      }
      if (!forced) break;
    }
    for (int j = first; j < n && ev[j].t <= now; j++) if (!done[j]) { done[j] = 1; r->fails++; r->bt[ev[j].v]++; if (r->fails > 12) return; }
    entityPhase(s);
    tileEntityPhase(s);
    if (now == A) layout(s, la, 0);
    if (now == A + PER) layout(s, lb, 1);
  }
  for (int a = 0; a < NL; a++) r->left += la[a] != lb[a];
  r->total = 3 * r->power + 2 * r->trig + 2 * r->extra + 6 * r->left + 20 * r->fails;
}
static void readModel(const char *f) {
  FILE *fp = fopen(f, "r"); if (!fp) { perror(f); exit(2); }
  if (fscanf(fp, "%d", &nn) != 1) exit(2);
  for (int i = 0; i < nn; i++) if (fscanf(fp, "%d %d %d %d %d", &N[i].x, &N[i].y, &N[i].z, &N[i].id, &N[i].ph) != 5) exit(2);
  if (fscanf(fp, "%d", &ne) != 1) exit(2);
  for (int i = 0; i < ne; i++) if (fscanf(fp, "%d %d %d %d %d %d", &E[i].u, &E[i].v, &E[i].w, &E[i].k, &E[i].cut, &E[i].pw) != 6) exit(2);
  if (fscanf(fp, "%d", &nc) != 1) exit(2);
  for (int i = 0; i < nc; i++) if (fscanf(fp, "%d %d %d %d %d %d %d", &cx[i], &cy[i], &cz[i], &col0[i], &orig[i][0], &orig[i][1], &orig[i][2]) != 7) exit(2);
  fclose(fp);
  int n = 0; for (int v = 0; v < nn; v++) { edgeFrom[v] = n; for (int e = 0; e < ne; e++) if (E[e].v == v) edgeIx[n++] = e; } edgeFrom[nn] = n;
}
static uint64_t rng = 88172645463325252ull;
static int rnd(int n) { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return (int)(rng % (uint64_t)n); }
static void save(const char *f, const Cand *c, const Score *r) {
  FILE *fp = fopen(f, "w");
  fprintf(fp, "total %d power %d trig %d extra %d left %d\ncol", r->total, r->power, r->trig, r->extra, r->left);
  for (int i = 0; i < nc; i++) fprintf(fp, " %d", c->col[i]);
  fprintf(fp, "\ndl"); for (int v = 0; v < nn; v++) fprintf(fp, " %d", c->dl[v]);
  fprintf(fp, "\npr"); for (int v = 0; v < nn; v++) fprintf(fp, " %d", c->pr[v]);
  fprintf(fp, "\n");
  for (int i = 0; i < nc; i++) if (c->col[i] != col0[i]) fprintf(fp, "%s (%d,%d,%d) -> %s\n", orig[i][2] < 0 ? "add at tick-324 cell" : "swap start", orig[i][0], orig[i][1], orig[i][2] < 0 ? -orig[i][2] : orig[i][2], c->col[i] == 2 ? "nothing" : c->col[i] ? "redstone" : "glass");
  for (int v = 0; v < nn; v++) if (r->bp[v] || r->bt[v]) fprintf(fp, "missing %s (%d,%d,%d) %s delay %d%s%s\n", N[v].id ? "retract" : "push", N[v].x, N[v].y, N[v].z - 20, "", c->dl[v], r->bp[v] ? " power" : "", r->bt[v] ? " trigger" : "");
  for (int a = 0; a < r->nx; a++) fprintf(fp, "extra t=%d (%d,%d,%d) %s\n", r->xp[a][0], r->xp[a][1], r->xp[a][2], r->xp[a][3] / 2, r->xp[a][3] & 1 ? "retract" : "push");
  fclose(fp);
}
static int load_cand(const char *f, Cand *c) {
  FILE *fp = fopen(f, "r"); if (!fp) return 0; char w[64]; int a, x;
  if (fscanf(fp, "%*s %d %*s %d %*s %d %*s %d %*s %d %63s", &a, &a, &a, &a, &a, w) != 6) { fclose(fp); return 0; }
  for (int i = 0; i < nc; i++) { if (fscanf(fp, "%d", &x) != 1) break; c->col[i] = (uint8_t)(x > 2 ? 2 : x); }
  if (fscanf(fp, "%63s", w) == 1) for (int v = 0; v < nn; v++) { if (fscanf(fp, "%d", &x) != 1) break; c->dl[v] = (int8_t)x; }
  if (fscanf(fp, "%63s", w) == 1) for (int v = 0; v < nn; v++) { if (fscanf(fp, "%d", &x) != 1) break; c->pr[v] = (int8_t)x; }
  fclose(fp); return 1;
}
int main(int argc, char **argv) {
  if (argc < 8) { fprintf(stderr, "usage: opt start push model drop seed seconds outfile [resume]\n"); return 2; }
  readModel(argv[3]); DROP = atoi(argv[4]); PER = DROP && DROP != 4 ? 15 : 18; rng ^= (uint64_t)atoi(argv[5]) * 0x9E3779B97F4A7C15ull; int secs = atoi(argv[6]);
  snap = newSt(); ST = newSt();
  if (setjmp(snap->jb)) { puts("ABORT in warm-up"); return 1; }
  load(snap, argv[1], argv[2]); while (now < 324) tick(snap);
  for (int i = 0; i < nc; i++) { P3 q = {cx[i], cy[i], cz[i]}; BS b = get(snap, toIx(snap, q)); if (TY(b) != (col0[i] ? T_RSB : T_GLASS)) { printf("cargo %d not where expected\n", i); return 1; } }
  zlo = 0; zhi = 0; { int mn = 999, mx = -999; for (int i = 0; i < nc; i++) { if (cz[i] < mn) mn = cz[i]; if (cz[i] > mx) mx = cz[i]; } zlo = mn - 6; zhi = zlo + 64; }
  int ncargo = nc;
  for (int x = 0; x < 4; x++) for (int y = 10; y < 14; y++) for (int z = zlo + 4; z < zlo + 40; z++) {   /* empty cells where a block may be added */
    P3 q = {x, y, z}; if (get(snap, toIx(snap, q)) != AIR || nc >= MC) continue;
    int near = 0; for (int d = 0; d < 6; d++) near |= get(snap, rel(toIx(snap, q), d, 1)) != AIR;
    if (near) { cx[nc] = x; cy[nc] = y; cz[nc] = z; col0[nc] = 2; orig[nc][0] = x; orig[nc][1] = y; orig[nc][2] = -z; nc++; } }
  for (int x = 0; x < 4; x++) for (int y = 10; y < 14; y++) for (int z = zlo + 4; z < zlo + 40; z++) {   /* every other empty cell, after the first ones so that old candidate files still load */
    P3 q = {x, y, z}; if (get(snap, toIx(snap, q)) != AIR || nc >= MC) continue;
    int near = 0; for (int d = 0; d < 6; d++) near |= get(snap, rel(toIx(snap, q), d, 1)) != AIR;
    if (!near) { cx[nc] = x; cy[nc] = y; cz[nc] = z; col0[nc] = 2; orig[nc][0] = x; orig[nc][1] = y; orig[nc][2] = -z; nc++; } }
  startTimes();
  static Cand best, cur, c; static Score rb, rc, r;
  for (int i = 0; i < nc; i++) cur.col[i] = (uint8_t)col0[i];
  if (argc > 8) load_cand(argv[8], &cur);
  if (argc > 8 && getenv("CONVERT")) {   /* restate a STRICT candidate's times as delays of the free timetable */
    static Ev tmp[(K + PRE) * MN]; STRICT = 1; if (timetable(&cur, tmp) > 0) for (int v = 0; v < nn; v++) cur.dl[v] = (int8_t)((ttime[K - 1][v] - FIRST - PER * (K - 1) - floorT[v]) / 3); STRICT = 0; }
  score(&cur, &rc); best = cur; rb = rc;
  if (getenv("FEAS")) {
    FEAS = 1; score(&cur, &rc);
    Set glass = {{0}}; for (int i = 0; i < nfc; i++) if (N[fc[i].v].id == 1) for (int a = 0; a < 4; a++) glass.b[a] |= fc[i].s.b[a];
    if (getenv("DUMP")) for (int i = 0; i < nfc; i++) { printf("c %c %d %d", N[fc[i].v].id ? 'R' : 'P', fc[i].v, fc[i].k); for (int b = 0; b < 256; b++) if (fc[i].s.b[b / 64] >> (b % 64) & 1) printf(" %d", tagSite[b]); printf("\n"); }
    int bad = 0, empty = 0; static uint8_t said[MN];
    for (int i = 0; i < nfc; i++) { int v = fc[i].v; if (N[v].id != 0 || said[v]) continue;
      int any = 0, free_ = 0; for (int a = 0; a < 4; a++) { any |= fc[i].s.b[a] != 0; free_ |= (fc[i].s.b[a] & ~glass.b[a]) != 0; }
      if (free_) continue; said[v] = 1;
      printf("%s push (%d,%d,%d) beat %d", any ? "conflict" : "noblock", N[v].x, N[v].y, N[v].z - 20, ((ttime[3][v] - FIRST) % PER) / 3); if (any) bad++; else empty++;
      static uint8_t by[MN]; memset(by, 0, sizeof by);
      for (int m = 0; m < nfc; m++) { int u = fc[m].v; if (N[u].id != 1 || by[u]) continue; int hit = 0; for (int a = 0; a < 4; a++) hit |= (fc[m].s.b[a] & fc[i].s.b[a]) != 0;
        if (hit) { by[u] = 1; printf(" | retract (%d,%d,%d) beat %d", N[u].x, N[u].y, N[u].z - 20, ((ttime[3][u] - FIRST) % PER) / 3); } }
      printf("\n"); }
    printf("feas: %d strokes seen, %d pushes in conflict, %d with no block in reach, fails %d, left %d\n", nfc, bad, empty, rc.fails, rc.left);
    return 0; }
  if (getenv("REPORT")) {   /* one line per failing stroke: what kind, which piston, which beat of the period */
    for (int v = 0; v < nn; v++) { if (rc.bp[v]) printf("power %s (%d,%d,%d) beat %d x%d\n", N[v].id ? "retract" : "push", N[v].x, N[v].y, N[v].z - 20, ttime[3][v] >= 0 ? ((ttime[3][v] - FIRST) % PER) / 3 : -1, rc.bp[v]);
      if (rc.bt[v]) printf("trig %s (%d,%d,%d) beat %d x%d\n", N[v].id ? "retract" : "push", N[v].x, N[v].y, N[v].z - 20, ((ttime[3][v] - FIRST) % PER) / 3, rc.bt[v]); }
    for (int a = 0; a < rc.nx; a++) { int t = rc.xp[a][0] - FIRST, k = t / PER; printf("extra %s (%d,%d,%d) beat %d x1\n", rc.xp[a][3] & 1 ? "retract" : "push", rc.xp[a][1], rc.xp[a][2], rc.xp[a][3] / 2 - k - 20, (t % PER) / 3); }
    return 0; }
  printf("start: total %d power %d trig %d extra %d left %d fails %d period-bad %d sites %d+%d\n", rc.total, rc.power, rc.trig, rc.extra, rc.left, rc.fails, rc.period, ncargo, nc - ncargo);
  save(argv[7], &best, &rb); fflush(stdout);
  if (!secs) return 0;
  time_t t0 = time(0); long it = 0, lastGain = 0; double temp = 3.0;
  while (rb.total > 0 && ((it & 255) || time(0) - t0 < secs)) {
    it++; c = cur;
    int kind = rnd(10), m = 1 + (rnd(4) == 0) + (rnd(8) == 0);
    for (int j = 0; j < m; j++) {
      if (kind < 3) {   /* recolour, half the time next to a piston that misses something */
        int a = rnd(ncargo);
        if (rnd(2)) for (int tr = 0; tr < 200; tr++) { int v = rnd(nn), b = rnd(nc); if (!(rc.bp[v] || rc.bt[v])) continue;
          if (abs(cx[b] - N[v].x) <= 2 && abs(cy[b] - N[v].y) <= 2 && abs(cz[b] - (N[v].z + 2)) <= 3) { a = b; break; } }
        c.col[a] = a < ncargo && rnd(3) && c.col[a] < 2 ? c.col[a] ^ 1 : (uint8_t)((c.col[a] + 1 + rnd(2)) % 3); }
      else if (kind == 3) { int a = rnd(nc); c.col[a] = (uint8_t)((c.col[a] + 1 + rnd(2)) % 3); }
      else if (kind == 4) { int a = rnd(nc), b = rnd(nc); uint8_t t_ = c.col[a]; c.col[a] = c.col[b]; c.col[b] = t_; }
      else if (kind == 5) c.pr[rnd(nn)] = (int8_t)(rnd(5) - 2);
      else {   /* move a stroke later or back, often one that is missing something */
        int v = rnd(nn); if (rnd(2)) for (int a = 0; a < 40; a++) { int u = rnd(nn); if (rc.bp[u] || rc.bt[u]) { v = u; break; } }
        if (kind == 9 && ne) { Edge *e = &E[edgeIx[edgeFrom[v] + rnd(edgeFrom[v + 1] - edgeFrom[v] > 0 ? edgeFrom[v + 1] - edgeFrom[v] : 1)]]; v = e->u; }
        int d = c.dl[v] + (rnd(2) ? 1 : -1); if (d < -10) d = -10; if (d > 10) d = 10; c.dl[v] = (int8_t)d;
        if (kind == 8) c.col[rnd(nc)] ^= 1;
      }
    }
    score(&c, &r);
    if (r.total <= rc.total || (r.total < 1000000 && exp((rc.total - r.total) / temp) * 1000 > rnd(1000))) { cur = c; rc = r; }
    if (r.total < rb.total) { best = c; rb = r; lastGain = it; save(argv[7], &best, &rb); printf("%ld s it %ld: total %d power %d trig %d extra %d left %d\n", (long)(time(0) - t0), it, r.total, r.power, r.trig, r.extra, r.left); fflush(stdout); }
    if (!(it & 511)) temp = temp > 0.4 ? temp * 0.97 : 3.0;
    if (it - lastGain > 60000) { cur = best; rc = rb; lastGain = it; temp = 3.0; }
  }
  printf("done: %ld iterations in %ld s, best %d\n", it, (long)(time(0) - t0), rb.total);
  return 0;
}
