Linked flying-machine chains (4 moves in 15 gt, PL12#: exactly push limit 12)
==============================================================

SIMULATOR ONLY. Nothing here was tested in the game. These are chains with two
open ends: they move a few cycles and stop. None of them flies on its own.

Files (.litematic to look at, .txt and .kicks for the engine)
  straight0_to_diagonal_up     samnrad's chain 0, then a new diagonal chain (up)
  straight0_to_diagonal_down   samnrad's chain 0, then a new diagonal chain (down)
  straight_to_diagonal_down    a new straight chain, then a new diagonal (down)
  diagonal_down_to_straight    the same two the other way round
  join_1_to_2_20 / join_2_to_1_20   samnrad's diagonal chains 1 and 2
The first name is at low x, the second at high x.
The new chain shapes were found by search (they are not in samnrad's files).

How they are started (engine only)
  A block update does not start them. At game tick 0 the engine is told to
  extend these pistons, in this order. I know of no way to do this in the
  game, so pasting a schematic will not start it.
  Positions are relative to the schematic's minimum corner (x, y, z).

straight0_to_diagonal_up
   1. sticky_piston at 5 3 28
   2. sticky_piston at 10 3 19
   3. sticky_piston at 15 5 10
   4. sticky_piston at 20 10 1
   5. sticky_piston at 2 3 31
   6. sticky_piston at 7 3 22
   7. piston        at 12 2 13
   8. piston        at 17 7 4
   9. sticky_piston at 4 0 30
  10. sticky_piston at 9 0 21
  11. sticky_piston at 14 1 12
  12. sticky_piston at 19 6 3
  13. piston        at 3 1 28
  14. piston        at 8 1 19
  15. sticky_piston at 13 2 11
  16. sticky_piston at 18 7 2

straight0_to_diagonal_down
   1. sticky_piston at 5 10 28
   2. sticky_piston at 10 10 19
   3. sticky_piston at 15 6 10
   4. sticky_piston at 20 1 1
   5. sticky_piston at 2 10 31
   6. sticky_piston at 7 10 22
   7. piston        at 14 8 9
   8. piston        at 19 3 0
   9. sticky_piston at 4 7 30
  10. sticky_piston at 9 7 21
  11. sticky_piston at 13 7 14
  12. sticky_piston at 18 2 5
  13. piston        at 3 8 28
  14. piston        at 8 8 19
  15. piston        at 12 7 13
  16. piston        at 17 2 4

straight_to_diagonal_down
   1. sticky_piston at 5 11 28
   2. sticky_piston at 10 11 19
   3. sticky_piston at 15 8 10
   4. sticky_piston at 20 3 1
   5. piston        at 2 8 31
   6. piston        at 7 8 22
   7. piston        at 12 8 13
   8. piston        at 17 3 4
   9. sticky_piston at 4 8 30
  10. sticky_piston at 9 8 21
  11. sticky_piston at 14 6 12
  12. sticky_piston at 19 1 3
  13. piston        at 3 7 29
  14. piston        at 8 7 20
  15. piston        at 13 6 11
  16. piston        at 18 1 2

diagonal_down_to_straight
   1. sticky_piston at 5 11 28
   2. sticky_piston at 10 6 19
   3. sticky_piston at 15 4 10
   4. sticky_piston at 20 4 1
   5. piston        at 2 11 31
   6. piston        at 7 6 22
   7. piston        at 12 1 13
   8. piston        at 17 1 4
   9. sticky_piston at 4 9 30
  10. sticky_piston at 9 4 21
  11. sticky_piston at 14 1 12
  12. sticky_piston at 19 1 3
  13. piston        at 3 9 29
  14. piston        at 8 4 20
  15. piston        at 13 0 11
  16. piston        at 18 0 2

join_1_to_2_20
   1. sticky_piston at 6 16 28
   2. sticky_piston at 11 11 19
   3. piston        at 3 19 31
   4. piston        at 8 14 22
   5. sticky_piston at 4 16 30
   6. sticky_piston at 9 11 21
   7. piston        at 3 16 29
   8. piston        at 8 11 20
   9. sticky_piston at 16 6 10
  10. sticky_piston at 21 1 1
  11. piston        at 15 7 9
  12. piston        at 20 2 0
  13. sticky_piston at 13 7 14
  14. sticky_piston at 18 2 5
  15. sticky_piston at 12 7 13
  16. sticky_piston at 17 2 4

join_2_to_1_20
   1. sticky_piston at 6 16 28
   2. sticky_piston at 11 11 19
   3. piston        at 5 17 27
   4. piston        at 10 12 18
   5. sticky_piston at 3 17 32
   6. sticky_piston at 8 12 23
   7. sticky_piston at 2 17 31
   8. sticky_piston at 7 12 22
   9. sticky_piston at 16 6 10
  10. sticky_piston at 21 1 1
  11. piston        at 13 9 13
  12. piston        at 18 4 4
  13. sticky_piston at 14 6 12
  14. sticky_piston at 19 1 3
  15. piston        at 13 6 11
  16. piston        at 18 1 2

Not joined
  samnrad's chains 7 or 9 or 0 directly to 1 or 2, and "yours" to chain 4.
  See NOTES.md.
