# Trees

Two spruces, two pines, two beeches, two oaks, two bushes and a fern. `tools/trees/build` makes them, as [content/images](../../content/images)`/sheet.images` and `trees.shapes`:

1. [sheets.py](sheets.py) puts scanned twigs and leaves together into pictures of branches, with strips of bark beside them.
2. [shapes.py](shapes.py) grows each tree from those pictures twice: from near, with at most 1,700 triangles, and from further away, with about 300.
3. [trees.py](trees.py) draws the near one from the side. That picture on three crossed squares is the tree from far away.

The scans were made by others and are free for any use. They aren't in the repository: [scans.txt](scans.txt) has the address and the SHA-256 of each file that is fetched.

| Used for | Scan | By | Licence |
|---|---|---|---|
| Spruces, and the bark of spruces and beeches | [Fir Tree 01](https://polyhaven.com/a/fir_tree_01) | Rico Cilliers and Rob Tuytel, Poly Haven | CC0 1.0 |
| Pines | [Pine Tree 01](https://polyhaven.com/a/pine_tree_01) | Rico Cilliers and Rob Tuytel, Poly Haven | CC0 1.0 |
| Ferns | [Fern 02](https://polyhaven.com/a/fern_02) | Rico Cilliers and Rob Tuytel, Poly Haven | CC0 1.0 |
| Leaves of beeches and bushes | [Leaf Set 024](https://ambientcg.com/a/LeafSet024) | ambientCG | CC0 1.0 |
| Leaves of oaks | [Leaf Set 016](https://ambientcg.com/a/LeafSet016) | ambientCG | CC0 1.0 |
| Bark of oaks | [Bark 012](https://ambientcg.com/a/Bark012) | ambientCG | CC0 1.0 |
| Bark of pines | [Bark 004](https://ambientcg.com/a/Bark004) | ambientCG | CC0 1.0 |

The licence was read on the page of each scan on 2026-12-26. [CC0](https://creativecommons.org/publicdomain/zero/1.0/) asks for no credit, and we give it anyway.

## Changing them

- `KINDS` in `shapes.py` has each tree's height, reach and colour. Their order counts: `KINDS` in `game/scenery/src/all/trees.rs` says which number is what, and has to have the same length.
- All pictures have the same mean, so the colour of a tree is that in `shapes.py`, whatever the scan's own.
- The same dice are thrown each time, so a build changes only what you changed.
- Look at `tools/looks`, and measure with `--measure`. If trees take too long, first lower `CHANGES` in `game/view/src/all/woods.rs`, the distances at which they get simpler.
