A chain hooked to a flying machine engine (4 moves in 15 gt, 5.333 b/s)
======================================================================

SIMULATOR ONLY. Nothing here was tested in the game.

Files (.litematic to look at; .txt and .kicks for the engine; .layers says which block is engine, chain layer or added)

  engine_chain_engine_144   engine, 3 chain layers, second engine behind: flies as a whole. 144 blocks.
                            PL20-25: every block makes 4 moves per 15 gt for 900 gt (19 and 26 break).
                            Not better than the engines we have (PL15, PL16): it only shows that the chain can be carried.

  engine_pulls_24_a/b/c     engine pulls the front of a 24-layer chain with one added sticky piston.
                            The far end is open, so the chain stalls from its loose tail, 12 gt per layer (about 280 gt in all).
                            The engine is unharmed. a: PL16-27, b: PL16-26, c: PL16-25 (15 breaks; first 300 gt compared).

How they are started (engine only)
  At tick 0 the engine is told to extend the pistons of the .kicks file, in order.
  No way to do this in the game is known, and no normal start has been looked for.
  The long flight of the 144-block machine needs the engine copy with the larger box.
