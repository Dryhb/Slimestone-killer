/* Harness around the 1.5 engine (../engine/c, copied unchanged): like umcases, but trigger lines may start with "at N";
   "set x y z block" writes a cell with no updates (to cut a power source in a what-if run).
   run start.txt ticks trigger.txt...   prints the same trace as umcases, every tick. */
#define main umcases_main
#include "../engine/c/drv_cases.c"
#undef main

typedef struct { int at; char line[256]; } Trig;

int main(int argc, char **argv) {
  if (argc < 3) { fprintf(stderr, "usage: run start.txt ticks [trigger.txt...]\n"); return 2; }
  static PB init[1 << 14]; static Trig trig[1024]; int ni = 0, nt = 0, m = atoi(argv[2]);
  static char l[8192]; char *tok[64];
  long mn[3] = {1L << 30, 1L << 30, 1L << 30}, mx[3] = {-(1L << 30), -(1L << 30), -(1L << 30)};
  for (int f = 1; f < argc; f++) {
    if (f == 2) continue;
    FILE *fp = fopen(argv[f], "r"); if (!fp) { perror(argv[f]); return 2; }
    while (fgets(l, sizeof l, fp)) {
      char copy[256]; snprintf(copy, sizeof copy, "%.255s", l);
      int n = split(l, tok); if (!n || tok[0][0] == '#') continue;
      int at = 0, k = 0; if (!strcmp(tok[0], "at")) { at = atoi(tok[1]); k = 2; }
      int x = k;  /* first coordinate */
      if (f == 1) { PB *o = &init[ni++]; o->p.x = atoi(tok[0]); o->p.y = atoi(tok[1]); o->p.z = atoi(tok[2]); parseState(tok + 3, n - 3, o); }
      else { trig[nt].at = at; snprintf(trig[nt++].line, 256, "%s", copy); x = k + 1; }
      for (int a = 0; a < 3; a++) { long c = atol(tok[x + a]); if (c < mn[a]) mn[a] = c; if (c > mx[a]) mx[a] = c; }
    }
    fclose(fp);
  }
  ST = calloc(1, sizeof(St)); St *s = ST;
  volatile int t = 0;
  int code = setjmp(s->jb);
  if (code) { printf("ABORT %d at tick %d\n", code, t); return 0; }
  resetSt(s, (int32_t)((mn[0] + mx[0]) / 2 - BX / 2), (int32_t)((mn[1] + mx[1]) / 2 - BY / 2), (int32_t)((mn[2] + mx[2]) / 2 - BZ / 2));
  /* print the whole box, so that a flyer is not cut off */
  { const long B[3] = {BX, BY, BZ}; for (int a = 0; a < 3; a++) { LO[a] = (mn[a] + mx[a]) / 2 - B[a] / 2 + 1; HI[a] = LO[a] + B[a] - 3; } }
  for (int i = 0; i < ni; i++) { Pos q = toIx(s, init[i].p); if (get(s, q) == AIR && validPos(s, q)) writeCell(s, q, init[i].b); }
  entInit(s);
  P3 pulse[64]; int np = 0, pulseAt[64];
  for (t = 0; t <= m; t++) {
    if (t) serverTick(s);
    for (int i = 0; i < np; i++) if (pulseAt[i] == t) setBlockState(s, toIx(s, pulse[i]), AIR, 3);
    for (int i = 0; i < nt; i++) if (trig[i].at == t) {
      char c2[256]; snprintf(c2, sizeof c2, "%s", trig[i].line);
      int n = split(c2, tok), k = !strcmp(tok[0], "at") ? 2 : 0; char **w = tok + k; n -= k;
      P3 p = {atoi(w[1]), atoi(w[2]), atoi(w[3])};
      if (!strcmp(w[0], "poke")) { PB o; parseState(w + 4, n - 4, &o); setBlockState(s, toIx(s, p), o.b, 3); }
      else if (!strcmp(w[0], "set")) { PB o; parseState(w + 4, n - 4, &o); writeCell(s, toIx(s, p), o.b); }   /* silent: no updates */
      else if (!strcmp(w[0], "use")) leverUse(s, toIx(s, p));
      else if (!strcmp(w[0], "pulse")) { setBlockState(s, toIx(s, p), (BS)T_RSB, 3); pulse[np] = p; pulseAt[np++] = t + 1; }
      else if (!strcmp(w[0], "update")) neighborChanged(s, toIx(s, p), T_AIR, toIx(s, p));
      else { fprintf(stderr, "bad trigger %s\n", w[0]); return 2; }
    }
    dump(s, t);
  }
  return 0;
}
