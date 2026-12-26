# Images of the ground

Scans of real surfaces, made by others and free for any use, from which `tools/images/pack` makes the files in [content/images](../../content/images). The scans themselves aren't in the repository: [list.txt](list.txt) has the address and the SHA-256 of each file that is fetched.

| Layer | Scan | By | Licence |
|---|---|---|---|
| Asphalt, also below white lines | [Asphalt 015](https://ambientcg.com/a/Asphalt015) | ambientCG | CC0 1.0 |
| Concrete, also of kerbs | [Concrete 042 A](https://ambientcg.com/a/Concrete042A) | ambientCG | CC0 1.0 |
| Gravel | [Gravel Floor](https://polyhaven.com/a/gravel_floor) | Jenelle van Heerden and Matterfield Photography, Poly Haven | CC0 1.0 |
| Grass | [Grass 004](https://ambientcg.com/a/Grass004) | ambientCG | CC0 1.0 |
| Dirt | [Dirt](https://polyhaven.com/a/dirt) | Charlotte Baglioni, Poly Haven | CC0 1.0 |

The licence was read on the page of each scan on 2026-12-26. [CC0](https://creativecommons.org/publicdomain/zero/1.0/) asks for no credit, and we give it anyway.

## Changing them

1. Choose an even scan, square and at least 1024 pixels wide. One with cracks, stains or single stones shows at once that it repeats.
2. Read the licence on its own page. Only CC0 is allowed here.
3. Change `list.txt` and the table above, and run `tools/images/pack`, which takes about half a minute.
4. Look at `tools/looks`. The colour of a surface is that in `game/scenery`, whatever the scan's own: the packer gives each one the same mean.
