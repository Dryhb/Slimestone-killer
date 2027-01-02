/* drive: the 18gt engine moved by a timetable instead of its redstone.  Every natural piston event is dropped; the strokes
   of the timetable are run by the engine's own piston code (power is faked for the length of the event).
   drive start push timetable from stop     timetable lines, in running order: "t x y z id"  (id 0 push, 1 retract) */
#include "sim.h"
typedef struct { int t, x, y, z, id; } E_;
static struct { Pos p; int id; } seen[4096]; static int nseen;   /* what the real wiring has queued for the current tick */
static int wasSeen(Pos p, int id) { for (int i = 0; i < nseen; i++) if (seen[i].p == p && seen[i].id == id) return 1; return 0; }
static void drain(St *s) {   /* drop what the real wiring queued; a dropped retraction gets its extended base back */
  for (int c = 0; c < 2; c++) { for (int k = 0; k < s->nev[c]; k++) { BEv *e = &s->ev[c][k]; BS st = get(s, e->pos); if (nseen < 4096 && !wasSeen(e->pos, e->id)) { seen[nseen].p = e->pos; seen[nseen++].id = e->id; } if (e->id == 1 && isPistonT(TY(st))) setMeta(s, e->pos, (e->param & 7) | 8, 2); } s->nev[c] = 0; }
}
static int force(St *s, Pos p, int id) {
  BS st = get(s, p); int f = FA(st);
  if (id == 0) {
    if (shouldBeExtended(s, p, f)) return eventReceived(s, p, st, 0, f);   /* real power: lend nothing */
    Pos c = -1; int d;
    for (d = 0; d < 6; d++) if (d != f && get(s, rel(p, d, 1)) == AIR) { c = rel(p, d, 1); break; }
    if (c < 0) c = rel(p, opp(f), 1);
    Cell save = *cmut(s, c); s->cell[c].bs = (BS)T_RSB;
    int ok = eventReceived(s, p, st, 0, f);
    s->cell[c] = save; return ok;
  }
  Pos cells[12]; int n = 0; Pos u = rel(p, D_UP, 1);
  for (int d = 0; d < 6; d++) if (d != f && TY(get(s, rel(p, d, 1))) == T_RSB) cells[n++] = rel(p, d, 1);
  for (int d = 0; d < 6; d++) if (d != D_DOWN && TY(get(s, rel(u, d, 1))) == T_RSB) cells[n++] = rel(u, d, 1);
  if (TY(get(s, rel(p, D_DOWN, 1))) == T_RSB && f == D_DOWN) cells[n++] = rel(p, D_DOWN, 1);
  for (int i = 0; i < n; i++) s->cell[cells[i]].bs = (BS)T_GLASS;
  setMeta(s, p, f, 2);
  int ok = eventReceived(s, p, get(s, p), 1, f);
  for (int i = 0; i < n; i++) if (get(s, cells[i]) == (BS)T_GLASS) s->cell[cells[i]].bs = (BS)T_RSB;
  return ok;
}
int main(int argc, char **argv) {
  ST = newSt(); St *s = ST; int from = atoi(argv[4]), stop = atoi(argv[5]);
  static E_ e[1 << 16]; int ne = 0, i = 0, fails = 0, done = 0;
  FILE *fp = fopen(argv[3], "r"); while (fscanf(fp, "%d %d %d %d %d", &e[ne].t, &e[ne].x, &e[ne].y, &e[ne].z, &e[ne].id) == 5) ne++; fclose(fp);
  if (setjmp(s->jb)) { printf("ABORT %d\n", now); goto out; }
  load(s, argv[1], argv[2]);
  while (now < from - 1) tick(s);
  while (now < stop) {
    now++; s->depth = 0; s->totalTime++;
    drain(s);
    while (i < ne && e[i].t <= now) {
      P3 q = {e[i].x, e[i].y, e[i].z}; Pos p = toIx(s, q); BS st = get(s, p);
      const char *why = !isPistonT(TY(st)) ? "nopiston" : B1(st) == (e[i].id == 0) ? (e[i].id ? "not-extended" : "extended") : 0;
      if (!why) { int pw = shouldBeExtended(s, p, FA(st)), okpw = pw == (e[i].id == 0), trig = wasSeen(p, e[i].id);
        if (getenv("LINKS") && now >= atoi(getenv("LINKS"))) printf("L %d %d %d %d %d %d %d\n", now, q.x, q.y, q.z, e[i].id, okpw, trig); }
      if (!why && !force(s, p, e[i].id)) why = "blocked";
      if (why) { if (fails++ < 12) printf("FAIL t=%d (%d,%d,%d) %s %s\n", now, q.x, q.y, q.z, e[i].id ? "retract" : "push", why); } else done++;
      drain(s); i++;
    }
    nseen = 0;
    entityPhase(s);
    tileEntityPhase(s);
    drain(s);
  }
out:
  printf("done %d fails %d of %d\n", done, fails, i);
  for (int y = 0; y < BY; y++) for (int z = 0; z < BZ; z++) for (int x = 0; x < BX; x++) { Pos p = (Pos)((y * BZ + z) * BX + x); BS v = s->cell[p].bs; if (v != AIR) { P3 q = toP3(s, p); printf("B %d %d %d %d:%d\n", q.x, q.y, q.z, BID[TY(v)], metaOf(v)); } }
  return 0;
}
