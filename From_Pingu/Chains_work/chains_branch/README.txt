A fork: one chain trunk drives two chains (4 moves in 15 gt)
==========================================================

SIMULATOR ONLY. Nothing here was tested in the game. It does not fly: like the
chains it is made of, it moves a few cycles and stops from its open ends.

Files
  branch_32   small version, 627 blocks
  branch_85   long version, used for the checks (needs a larger engine box)
  .litematic to look at; .txt, .kicks, .layers (arm and layer of each block) for the engine

What holds
  PL17-19: trunk and both arms move like the plain chain. Push limit 16: fails. Without the 7 coupling blocks the second arm dies.
What does not
  The arms are not independent: cutting arm A also breaks arm B, because they
  lie side by side all the way. Each arm needs its own start: the trunk keeps
  the second arm going, it does not launch it.
How it is started (engine only)
  At tick 0 the engine is told to extend the pistons of the .kicks file, in
  order. I know of no way to do this in the game.

fork_apart (arms that turn away from each other; use these)
  fork_apart_416    short, 416 blocks
  fork_apart_long   long, used for the checks (needs a larger engine box)
  Arm A goes back and down, arm B back and up, so they drift apart.
  PL17-19 (from 20 to 24 only two layers at a loose end differ;
  the second arm fails from 25; 16 fails).
  Cutting arm B harms nothing. Cutting arm A leaves B running only if the cut
  is well behind the turn (5 layers and more; cuts nearer than that break B).
