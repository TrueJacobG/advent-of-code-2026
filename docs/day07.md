# Day 7

Every line is an equation. Same for `x` and `y`.

```
P is at 3,4          P          = (3, 4)
P is +1,-2 from Q    P - Q      = (1, -2)
P is between A and B 2P - A - B = (0, 0)
```

## Why not just follow the chain

Part 1 could, `SHOVEL` only depends on known places. Part 2 can't: `X` sits in a loop.

```mermaid
flowchart LR
  A["A at 0,0"] --> B["B between A and C"]
  C["C is +4,+4 from B"] --> B
  B --> C
  C --> X["X is +1,+0 from C"]
```

`B` needs `C`, `C` needs `B`. Solve them together:

```
B = (A + C) / 2,  C = B + 4   ->   B = 4,  C = 8,  X = 9
```

## Both parts: one linear system

- one column per place, two extra columns for the `x` and `y` results
- one row per line

```
        A   B   C   X  |  x  y
at      1   0   0   0  |  0  0
between -1  2  -1   0  |  0  0
offset  0  -1   1   0  |  4  4
offset  0   0  -1   1  |  1  0
```

Gauss-Jordan:

- per column pick the row with the biggest value, the pivot
- divide the row so the pivot is 1
- subtract it from every other row, the column becomes 0 elsewhere

After that, a place's row reads `place = x, y` directly.

Some places never get pinned down, undefined names. Check: the target's row must not lean on a free column. Else error.

~800 lines x ~900 places, dense `f64`, fast enough.

## Rust

- `struct Equation { terms: Vec<(String, f64)>, equals: (f64, f64) }`
- `total_cmp` to compare `f64`, plain `cmp` doesn't exist for floats
- `matrix.swap(a, b)` swaps rows
- `tidy` rounds to the nearest half, so `14150.000001` prints `14150`
