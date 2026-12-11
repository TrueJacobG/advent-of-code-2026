# Day 3

## Part 1

Count squares with a tree on every corner. Axis aligned only.

Every tree is a top left corner. Try every side length, check the other 3.

```
A . . B      A = (r, c)
. . . .      B = (r, c + s)
. . . .      C = (r + s, c)
C . . D      D = (r + s, c + s)
```

O(trees \* size).

## Part 2

Rotated squares count too.

Take any two trees A, B as one edge. Turn the edge 90° to get the other two corners.

```
edge  A -> B = (dr, dc)
turn        = (-dc, dr)

D = B + turn
C = A + turn
```

```
. . . . .
. . C . .     A = (2, 0)   B = (4, 1)
A . . . .     A -> B = (2, 1)
. . . D .     turn   = (-1, 2)
. B . . .     D = (3, 3)   C = (1, 2)
```

Both C and D are trees: found a square.

Every square is found 4 times, once per edge going the same way round. So divide by 4.

1332 trees -> 1.7M pairs, fast enough.

## Rust

- `HashSet<(i64, i64)>` for O(1) "is there a tree here"
- `i64`, not `usize`, because turned points can go negative
- `grid.get(row).and_then(|r| r.get(col))`, out of range is just `None`
