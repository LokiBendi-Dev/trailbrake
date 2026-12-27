# People and boards

What stands beside the track and needs a picture: rows of people on their seats, people who stand at the pits and the marshals' posts, and boards of made-up brands. `tools/trees/build` makes them as the last sheet of [content/images](../../content/images)`/sheet.images`, since all sheets are in one file.

Nothing here is a scan, a photo or a font. [beside.py](beside.py) draws every person and every letter from circles, lines and boxes, so there is no licence to name, and nobody real is shown. The brands are made up too: Gummibert (tyres), Stehdichein (brakes), Schmierulin (oil), Zapflust (fuel), Spritzig (lemonade), Radio Waldkauz, and the Falkenbruchring and Trailbrake themselves.

## Changing them

- `board` draws a board of 4 by 1 m, and `row` a row of people. `LETTERS` has only the letters that were needed so far, so a new name may need another one.
- `game/scenery/src/all/sheet.rs` says where each picture is on the sheet. Both have to agree.
- Where things stand is in `content/tracks/NAME.scene`, and how they are built in `game/scenery/src/all`: `barriers.rs`, `stands.rs` and `signs.rs`.
- The same dice are thrown each time, so a build changes only what you changed.
