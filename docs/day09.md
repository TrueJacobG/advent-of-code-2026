# Day 9

Every tile is a set of shapes it could still be. 6 shapes -> 6 bits.

```
|  -  F  7  L  J
1  2  4  8  16 32

.  = 0b111111, anything
F  = 0b000100, known
#  = None, blocked
```

## Part 1

Look at each side of a `.`:

```mermaid
flowchart TD
  A["neighbor shapes that connect back"] --> B{"how many?"}
  B -- "none, or blocked" --> C["drop my shapes pointing there"]
  B -- "all of them" --> D["keep only my shapes pointing there"]
  B -- some --> E["no info"]
```

Repeat over the whole board until nothing changes. Tiles down to 1 bit are known, score those.

```
. . #        top left: nothing above, nothing left -> only F
. . .
```

## Part 2

Every tile must be on one single loop. Bits per tile aren't enough, so think in wires between tiles: `On`, `Off`, `Unknown`.

Rules per open tile:

- 2 wires `On` -> the rest `Off`
- exactly 2 wires not `Off` -> both `On`
- 1 wire `On`, and a wire would close a loop too early -> `Off`

Too early loop:

```
F - 7      joining these two ends closes a loop
|   ?      but other tiles are still outside it
L - J  -> not allowed, unless it's the very last wire
```

`path_end[t]` = the other end of the path `t` is on. Joining two ends that point at each other = loop.

When the rules get stuck:

```mermaid
flowchart TD
  A["propagate rules"] --> B{"all wires done?"}
  B -- yes --> Z["solved"]
  B -- no --> C["pick a tile with 1 wire on, guess the next wire On"]
  C --> D{"copy solves?"}
  D -- yes --> Z
  D -- no --> E["that wire is Off"]
  E --> A
```

## Rust

- bitmask: `shapes & bit != 0`, `count_ones()`, `trailing_zeros()`
- `#[derive(Clone)]` on `Circuit`, a guess works on a copy, the original stays clean
- `struct Contradiction` + `Result<(), Contradiction>`, `?` bails out of a bad guess
- `let ... else { continue }`
