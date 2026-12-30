/* jsim.c: library on top of the C engine (engine/umengine.h, copied from Core_slimestone). One JSim per thread.
   - push limit at run time;
   - flies any distance: the box follows the machine (absolute positions stay, the hash order of the game needs them);
   - block entities are recycled.
   Codes: 0 fine, 253 out of the model, 254 too big for the box. After a code != 0 the state is of no use until js_reset. */
#define BX 224
#define BY 128
#define BZ 192
#define MAXBE (1 << 13)
#define MAXL 1024
#define MAXUP 16384
#include "engine/umengine.h"
#define FUEL 1000000
typedef struct { St s; Cell *keepc; int32_t *keepi; int32_t mv[1 << 15]; } JSim;

static void clearAll(St *s) {
  for (int i = 0; i < s->ntl; i++) { int c = s->tlist[i]; s->cell[c] = AIRCELL; s->touched[c] = 0; }
  s->ntl = 0;
}
JSim *js_new(void) {
  JSim *j = calloc(1, sizeof(JSim));
  if (!j) return 0;
  j->keepc = malloc(sizeof(Cell) * NCELL); j->keepi = malloc(sizeof(int32_t) * NCELL);
  if (!j->keepc || !j->keepi) { free(j->keepc); free(j->keepi); free(j); return 0; }
  for (long i = 0; i < NCELL; i++) j->s.cell[i] = AIRCELL;
  return j;
}
void js_free(JSim *j) { if (j) { free(j->keepc); free(j->keepi); free(j); } }
/* The middle of the box goes to x, y, z. */
void js_reset(JSim *j, int x, int y, int z, int limit) {
  St *s = &j->s; clearAll(s);
  s->ox = x - BX / 2; s->oy = y - BY / 2; s->oz = z - BZ / 2;
  s->gameTime = 0; s->subTick = 0; s->nticks = 0; s->nev = 0; s->handling = 0;
  s->nbes = 0; s->nwr = 0; s->ntickers = 0; s->npend = 0; s->tickingBE = 0;
  s->nstack = 0; s->nadded = 0; s->upCount = 0;
  s->nent = 0; s->nlive = 0; s->entIds = 0; s->entSeq = 0; s->noclip = -1; s->entFuel = FUEL;
  s->limit = limit; s->mv = j->mv; s->capmv = 1 << 15; s->nmv = 0; s->npow = 0;
}
int js_put(JSim *j, int x, int y, int z, uint32_t bs) {      /* no updates */
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; writeCell(s, toIx(s, p), bs); return 0;
}
int js_set(JSim *j, int x, int y, int z, uint32_t bs) {      /* as a player does */
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; setBlock(s, FUEL, toIx(s, p), bs, 3, 512); return 0;
}
int js_update(JSim *j, int x, int y, int z) {                /* one neighbour update for this block; an observer sees something instead */
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; Pos at = toIx(s, p); BS b = get(s, at);
  if (TY(b) == T_OBS) { if (!B1(b) && !hasTick(s, at, T_OBS)) scheduleTick(s, at, T_OBS, 2); }
  else addAndRun(s, FUEL, uSimple(at, T_AIR));
  return 0;
}
/* Power from outside at this place: 1 on, 2 off, 3 on and off again with all that comes of it, within no time. The place and those around it get updates. */
static void events(St *s) { int was = s->handling; s->handling = 1; runBlockEvents(s, FUEL); s->handling = was; }
int js_power(JSim *j, int x, int y, int z, int kind) {
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; Pos at = toIx(s, p);
  for (int on = kind != 2; on >= (kind == 1); on--) {
    if (on) { if (s->npow == 64) return 254; s->pow[s->npow++] = at; }
    else for (int i = 0; i < s->npow; i++) if (s->pow[i] == at) { s->pow[i] = s->pow[--s->npow]; break; }
    addAndRun(s, FUEL, uSimple(at, T_RSB)); updateNeighborsAt(s, FUEL, at, T_RSB);
    if (kind == 3) events(s);
  }
  return 0;
}
/* This piston extends as if it had power. js_check a tick later: now it looks whether it has. */
int js_extend(JSim *j, int x, int y, int z) {
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; Pos at = toIx(s, p); BS b = get(s, at);
  if (TY(b) == T_PISTON && moveBlocks(s, FUEL, at, FA(b), B2(b), 1)) setBlock(s, FUEL, at, PISTON(B2(b), FA(b), 1), 67, 512);
  return 0;
}
int js_check(JSim *j, int x, int y, int z) {
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; Pos at = toIx(s, p); BS b = get(s, at);
  if (TY(b) == T_PISTON) checkIfExtend(s, FUEL, at, b);
  return 0;
}
int js_fire(JSim *j, int x, int y, int z) {                  /* an observer saw something */
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; scheduleTick(s, toIx(s, p), T_OBS, 2); return 0;
}
/* Between ticks: keeps only what is alive, and puts the machine back in the middle of the box if it is near a side. */
static int tidy(JSim *j) {
  St *s = &j->s;
  int lo[3] = {BX, BY, BZ}, hi[3] = {-1, -1, -1}, n = 0;
  for (int i = 0; i < s->ntl; i++) {
    int c = s->tlist[i]; if (isAirB(s->cell[c].bs)) continue;
    int p[3] = {c % BX, c / (BX * BZ), (c / BX) % BZ};
    for (int a = 0; a < 3; a++) { if (p[a] < lo[a]) lo[a] = p[a]; if (p[a] > hi[a]) hi[a] = p[a]; }
    n++;
  }
  if (!n) return 0;
  const int size[3] = {BX, BY, BZ}, room = MG + 4; int by[3], move = 0;
  for (int a = 0; a < 3; a++) {
    int near = lo[a] < room || hi[a] >= size[a] - room;
    by[a] = near ? (size[a] - 1 - lo[a] - hi[a]) / 2 : 0;
    if (near && (lo[a] + by[a] < room || hi[a] + by[a] >= size[a] - room)) return 254;
    move |= by[a] != 0;
  }
  if (!move && s->nbes < MAXBE / 2 && s->nwr < MAXBE / 2) return 0;
  if (move && s->nlive > 0) {
    for (int i = 0; i < s->nent; i++) {
      Ent *e = &s->ents[i]; if (e->removed) continue;
      e->p[0] += by[0]; e->p[1] += by[1]; e->p[2] += by[2];
      e->old[0] += by[0]; e->old[1] += by[1]; e->old[2] += by[2];
      e->bb.lo[0] += by[0]; e->bb.lo[1] += by[1]; e->bb.lo[2] += by[2];
      e->bb.hi[0] += by[0]; e->bb.hi[1] += by[1]; e->bb.hi[2] += by[2];
      e->bp[0] += by[0]; e->bp[1] += by[1]; e->bp[2] += by[2];
      e->sup[0] += by[0]; e->sup[1] += by[1]; e->sup[2] += by[2];
    }
  }
  int32_t d = by[0] + by[2] * BX + by[1] * BX * BZ; int m = 0;
  /* block entities that are alive, in the order in which they tick */
  static _Thread_local BE keep[MAXBE]; int nk = 0;
  for (int i = 0; i < s->ntickers; i++) { int id = s->wr[s->tickers[i]]; if (id >= 0 && !s->bes[id].removed) keep[nk++] = s->bes[id]; }
  for (int i = 0; i < s->ntl; i++) { int c = s->tlist[i]; if (!isAirB(s->cell[c].bs)) { j->keepi[m] = c; j->keepc[m++] = s->cell[c]; } }
  clearAll(s);
  s->ox -= by[0]; s->oy -= by[1]; s->oz -= by[2];
  for (int i = 0; i < m; i++) { Cell *c = cmut(s, j->keepi[i] + d); c->bs = j->keepc[i].bs; c->be = -1; c->tk = -1; }
  for (int i = 0; i < nk; i++) {
    s->bes[i] = keep[i]; s->bes[i].pos += d; s->wr[i] = i; s->tickers[i] = i;
    Cell *c = cmut(s, s->bes[i].pos); c->be = i; c->tk = i;
  }
  s->nbes = s->nwr = s->ntickers = nk;
  for (int i = 0; i < s->nticks; i++) s->ticks[i].pos += d;
  for (int i = 0; i < s->nev; i++) s->ev[i].pos += d;
  for (int i = 0; i < s->npow; i++) s->pow[i] += d;
  return 0;
}
int js_tick(JSim *j) {
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  code = tidy(j); if (code) return code;
  s->nmv = 0;
  serverTick(s, FUEL);
  return 0;
}
/* Live entities in creation order, 18 int32s each: type, bs, time, onGround, fuse, flags, p[0..3] - (lx,ly,lz) bits, v[0..3] bits. */
int js_entities(JSim *j, int lx, int ly, int lz, int32_t *out, int cap) {
  St *s = &j->s; int n = 0;
  for (int i = 0; i < s->nent; i++) {
    Ent *e = &s->ents[i]; if (e->removed) continue;
    if (n == cap) return -1;
    int32_t *o = out + 18 * n++;
    o[0] = e->type; o[1] = (int32_t)e->bs; o[2] = e->time; o[3] = e->onGround; o[4] = e->fuse;
    o[5] = e->hColl | (e->vColl << 1) | (e->vCollBelow << 2) | (e->noBlocks << 3) | (e->hasSup << 4);
    double d[6] = { e->p[0] + s->ox - lx, e->p[1] + s->oy - ly, e->p[2] + s->oz - lz, e->v[0], e->v[1], e->v[2] };
    memcpy(o + 6, d, sizeof(d));
  }
  return n;
}
/* Nothing on its way any more? */
int js_quiet(JSim *j) { St *s = &j->s; return s->nticks == 0 && s->nev == 0 && s->ntickers == 0 && s->npend == 0 && s->nlive == 0; }
/* The block entity of this cell that still ticks, or 0. */
static BE *ticking(St *s, int c) {
  Cell *e = &s->cell[c];
  return e->tk >= 0 && e->be >= 0 && s->wr[e->tk] == e->be && !s->bes[e->be].removed ? &s->bes[e->be] : 0;
}
static int out_cell(St *s, int c, int32_t *out, int cap, int *n) {
  Cell *e = &s->cell[c];
  if (*n == cap) return -1;
  P3 p = toP3(s, c); int32_t *o = out + 6 * (*n)++;
  o[0] = p.x; o[1] = p.y; o[2] = p.z; o[3] = (int32_t)e->bs; o[4] = 0; o[5] = -1;
  if (e->be >= 0 && !s->bes[e->be].removed) { BE *b = &s->bes[e->be]; o[4] = (int32_t)b->moved; o[5] = b->progress | b->dir << 4 | b->extending << 8 | b->source << 9; }
  return 0;
}
/* All blocks as x, y, z, state, then for a moving one what it is and its progress (0..2) | direction << 4 | extending << 8 | source << 9, else 0, -1.
   The moving ones come last, in the order in which their block entities tick. */
int js_cells(JSim *j, int32_t *out, int cap) {
  St *s = &j->s; int n = 0;
  for (int i = 0; i < s->ntl; i++) {
    int c = s->tlist[i]; if (isAirB(s->cell[c].bs) || ticking(s, c)) continue;
    if (out_cell(s, c, out, cap, &n)) return -1;
  }
  for (int i = 0; i < s->ntickers + s->npend; i++) {
    int w = i < s->ntickers ? s->tickers[i] : s->pendingT[i - s->ntickers], id = s->wr[w];
    if (id < 0 || s->bes[id].removed) continue;
    int c = s->bes[id].pos;
    if (s->cell[c].tk != w || isAirB(s->cell[c].bs) || !ticking(s, c)) continue;
    if (out_cell(s, c, out, cap, &n)) return -1;
  }
  return n;
}
/* Pending block events in their order: x, y, z, block, and its two numbers. */
int js_events(JSim *j, int32_t *out, int cap) {
  St *s = &j->s; if (s->nev > cap) return -1;
  for (int i = 0; i < s->nev; i++) { P3 p = toP3(s, s->ev[i].pos); int32_t *o = out + 6 * i;
    o[0] = p.x; o[1] = p.y; o[2] = p.z; o[3] = s->ev[i].type; o[4] = s->ev[i].b0; o[5] = s->ev[i].b1; }
  return s->nev;
}
/* For rebuilding a world between two ticks, after js_reset and js_put. A moving block: its state, what it is, and `how` as js_cells gives it.
   Their block entities tick in the order of these calls. */
int js_put_moving(JSim *j, int x, int y, int z, uint32_t bs, uint32_t moved, int how) {
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; Pos at = toIx(s, p); writeCell(s, at, bs);
  int id = newBE(s, at, bs, moved, how >> 4 & 7, how >> 8 & 1, how >> 9 & 1);
  setBlockEntity(s, id);
  BE *b = &s->bes[id];
  b->progress = how & 15; b->progressO = b->progress ? b->progress - 1 : 0;
  b->lastTicked = b->progress ? s->gameTime : -1;
  return 0;
}
/* A scheduled tick in so many ticks, after those that are there. The block may have left already: then it is an observer's. */
int js_put_tick(JSim *j, int x, int y, int z, int delay) {
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; Pos at = toIx(s, p); scheduleTick(s, at, TY(get(s, at)) == T_LAMP ? T_LAMP : T_OBS, delay); return 0;
}
int js_put_event(JSim *j, int x, int y, int z, int type, int b0, int b1) {
  St *s = &j->s; int code = setjmp(s->jb); if (code) return code;
  P3 p = {x, y, z}; blockEvent(s, toIx(s, p), type, b0, b1); return 0;
}
/* Scheduled ticks in their order: x, y, z, block, how long from now. */
int js_ticks(JSim *j, int32_t *out, int cap) {
  St *s = &j->s; if (s->nticks > cap) return -1;
  for (int i = 0; i < s->nticks; i++) { P3 p = toP3(s, s->ticks[i].pos); int32_t *o = out + 5 * i;
    o[0] = p.x; o[1] = p.y; o[2] = p.z; o[3] = s->ticks[i].type; o[4] = (int32_t)(s->ticks[i].trigger - s->gameTime); }
  return s->nticks;
}
/* The moves of the last tick, in order: piston x, y, z, direction, extending, count, then x, y, z of every block before the move. */
int js_moves(JSim *j, int32_t *out, int cap) {
  St *s = &j->s; int n = 0;
  for (int i = 0; i < s->nmv;) {
    int32_t *m = s->mv + i; int k = m[3];
    if (n + 6 + 3 * k > cap) return -1;
    P3 p = toP3(s, m[0]); out[n++] = p.x; out[n++] = p.y; out[n++] = p.z; out[n++] = m[1]; out[n++] = m[2]; out[n++] = k;
    for (int q = 0; q < k; q++) { P3 b = toP3(s, m[4 + q]); out[n++] = b.x; out[n++] = b.y; out[n++] = b.z; }
    i += 4 + k;
  }
  return n;
}
