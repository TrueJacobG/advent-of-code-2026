# Day 11

## Part 1

Run it. One register, two instructions, optional condition.

```rust
enum Operation { Add(i64), SubtractFrom(i64) }
enum Condition { Always, Below(i64), Above(i64) }
```

## Part 2

Which starting values end at 2026? Run it backwards.

Keep a set of values as ranges. Start: `[2026, 2026]`. For each line, bottom to top:

```mermaid
flowchart TD
  T["targets after this line"] --> U["undo the op"]
  U --> R["keep the part where the condition is true"]
  T --> S["keep the part where the condition is false, op skipped"]
  R --> M["merge touching ranges"]
  S --> M
  M --> N["targets before this line"]
```

Undo:

```
acc + x      t      ->  t - x
x - acc      t      ->  x - t      range flips: [lo, hi] -> [x - hi, x - lo]
```

Example, line `acc = 0 - acc if acc < 0`, targets `[10, 10]`:

```
op ran     acc was -10, and -10 < 0    ok
op skipped acc was  10, and  10 >= 0   ok
before     [-10, -10] [10, 10]
```

Answer = sum of range sizes.

## Why not forward

Forward, every condition splits a range in two. 190 lines -> it doubles and never ends. Backwards, ranges merge, max ~95k.

## Rust

- `type Range = (i64, i64)`
- `(low <= high).then_some((low, high))` -> `Option`
- `merged.last_mut()` + match guard to extend the last range
