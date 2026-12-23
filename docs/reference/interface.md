# Interface

The look of what the player reads: the colours, the type, the words and the signs. The rules live
in `crates/game/src/ui.rs` and `crates/game/src/sign.rs`.

## Rules

- The game draws no button. The player acts with the thumbs, the keys or the gamepad.
- The screen stays almost empty while riding: the marks under the thumbs, the signs above the
  clients, and now and then a short message.
- Every word exists in French and in English. French comes first. The English sentence is written
  as its own sentence.
- Every word sits on charcoal paper, never on the street.
- A sign says what it means with its shape. The colour only helps.

## Colours

The approved colours are in `style/palette.toml` of `benskin-assets`.

| Name | Hex | Contrast on charcoal |
|---|---|---|
| Cream | `#eadfc8` | 12.95 |
| Ripe plantain | `#e8b62c` | 9.10 |
| Bike red | `#c8362b` | 3.28 |
| Charcoal | `#1e1b1a` | the paper |

WCAG asks for 4.5 for small text (AA), 7 for AAA, and 3 for a shape or a big text. Cream and ripe
plantain sit above AAA on charcoal. Bike red passes only for a shape, so it never carries a word.

The start page of the browser version uses ink `#10222e` on sky `#9ec7e0`: 9.07. Its version line
was white at half opacity, at 1.36. It now uses the ink at 80%: 5.76.

## Type

| Name | Size | Use |
|---|---|---|
| Small | 18 px | the shortest note |
| Body | 24 px | a sentence |
| Title | 32 px | the name of a menu |

The sizes are logical pixels, so they grow with the density of the screen. 18 is the smallest
size: below it, a thin line does not read in the sun. The narrowest phone screen is 320 px wide,
which fits 19 characters at the body size.

## Words

| What | French | English |
|---|---|---|
| The lowest tier | Qualité : basse | Quality: low |
| The middle tier | Qualité : moyenne | Quality: medium |
| The highest tier | Qualité : haute | Quality: high |
| F2 swapped the thumbs | Pouces échangés | Thumbs swapped |
| The language is French | Langue : français | Language: French |
| The language is English | Langue : anglais | Language: English |

A test holds each label to both languages, and to the width of the narrowest screen.

## Signs

| Mood | Shape | Colour |
|---|---|---|
| Calm | nothing | |
| Worried | an exclamation mark, tall and thin | ripe plantain |
| Wants off | a cross, as wide as it is high | bike red |

Each sign carries a charcoal edge, so it reads on dust as well as on asphalt. A test holds that
the two shapes differ: a player who does not tell the colours apart still reads the mood.

## Not done yet

The game draws no text yet. No menu exists either: the quality tier, the thumbs and the look
settings change on a key today. The menus come with their own tickets: the quality picker (#24),
the touch rules (#80), the mini-map (#81) and the money (#28). The language has no key and no menu
yet: the words wait in `ui.rs`.
