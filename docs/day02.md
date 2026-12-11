# Day 2

## Part 1

The track is a loop of 6 colors. Each instruction: go to the next waypoint of that color.

```mermaid
flowchart LR
  r --> o --> y --> g --> b --> v --> r
```

Colors are indexes 0..5. From `from` to `to`:

```
steps = (to + 6 - from) % 6
steps == 0  ->  6   (same color = full lap)
```

`r -> b` = 4, `b -> b` = 6, `v -> b` = 5. Add them up.

## Part 2

Same letters, any order. Each move: take the color that goes furthest.

```mermaid
flowchart TD
  A["count letters per color"] --> B{"any left?"}
  B -- yes --> C["pick color with max distance from here"]
  C --> D["add distance, move, use one letter"]
  D --> B
  B -- no --> E["total"]
```

From one spot the 6 colors are at distances 1..6, all different, so there is never a tie.

## Rust

- `TRACK.find(color)` gives the index, `ok_or(...)?` for unknown letters
- `max_by_key(|&c| distance(position, c))`
- `while let Some(target) = ...` loops until no letter is left

O(n \* 6).
