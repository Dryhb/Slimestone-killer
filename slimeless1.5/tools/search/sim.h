/* sim.h: in-process use of the 1.5 engine (../../engine/c, untouched).  tick() is serverTick() with the block event loop
   written out here, so that every piston stroke that really happens can be logged. */
#define main umcases_main
#include "../../engine/c/drv_cases.c"
#undef main

typedef struct { int t, x, y, z, id, f, sticky; } Stroke;
#define MAXS 20000
static Stroke slog[MAXS]; static int nslog; static int now;

/* a faked link: this queued event is run with a redstone block lent to cell fpw for the length of the event */
static Pos fpos = -1, fpw = -1, held = -1;
static int fwait = -1, fpar = 0;   /* fwait: tick in which to queue the faked event once all real events of it are done */   /* held: kept extended until real power reaches it */

static void tick(St *s) {
  s->depth = 0; s->totalTime++; now++;
  tickUpdates(s);
 again:
  while (s->nev[s->evCur] > 0) {
    int i = s->evCur; s->evCur ^= 1;
    for (int k = 0; k < s->nev[i]; k++) {
      BEv e = s->ev[i][k]; BS st = get(s, e.pos);
      if (TY(st) != e.blk) continue;
      if (e.pos == held && e.id == 1) { setMeta(s, e.pos, e.param | 8, 2); continue; }
      Cell save; int lend = e.pos == fpos && e.id == 0;
      if (lend) { save = *cmut(s, fpw); s->cell[fpw].bs = (BS)T_RSB; }
      int ok = eventReceived(s, e.pos, st, e.id, e.param);
      if (lend) { s->cell[fpw] = save; fpos = -1; if (ok) held = e.pos; }
      if (ok && nslog < MAXS) {
        P3 q = toP3(s, e.pos);
        slog[nslog++] = (Stroke){now, q.x, q.y, q.z, e.id, e.param & 7, TY(st) == T_STICKY};
      }
    }
    s->nev[i] = 0;
  }
  if (fwait == now) { fwait = -1; addBlockEvent(s, fpos, TY(get(s, fpos)), 0, fpar); goto again; }
  entityPhase(s);
  tileEntityPhase(s);
  if (held >= 0 && TY(get(s, held)) == T_STICKY && shouldBeExtended(s, held, FA(get(s, held)))) held = -1;
}

/* a start file, then the "poke" lines of a trigger file */
static void load(St *s, const char *start, const char *trig) {
  static char l[8192]; char *tok[64];
  resetSt(s, -BX / 2 + 2, -BY / 2 + 12, -10);   /* room for a long flight in +z */
  now = 0; nslog = 0;
  FILE *fp = fopen(start, "r"); if (!fp) { perror(start); exit(2); }
  while (fgets(l, sizeof l, fp)) {
    int n = split(l, tok); if (!n || tok[0][0] == '#') continue;
    PB o; P3 p = {atoi(tok[0]), atoi(tok[1]), atoi(tok[2])}; parseState(tok + 3, n - 3, &o);
    Pos q = toIx(s, p); if (get(s, q) == AIR) writeCell(s, q, o.b);
  }
  fclose(fp);
  entInit(s);
  fp = fopen(trig, "r"); if (!fp) { perror(trig); exit(2); }
  while (fgets(l, sizeof l, fp)) {
    int n = split(l, tok); if (!n || tok[0][0] == '#') continue;
    if (!strcmp(tok[0], "poke")) { PB o; P3 p = {atoi(tok[1]), atoi(tok[2]), atoi(tok[3])}; parseState(tok + 4, n - 4, &o); setBlockState(s, toIx(s, p), o.b, 3); }
  }
  fclose(fp);
}
static St *newSt(void) { St *s = calloc(1, sizeof(St)); if (!s) exit(2); for (long i = 0; i < NCELL; i++) { s->cell[i].bs = AIR; s->cell[i].te = -1; } return s; }
