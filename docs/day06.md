# Day 6

## Part 1

The input is just a graph. Rebuild the grid from it.

```mermaid
flowchart LR
  L7["7"] --- L2["2"] --- L9["9"]
  L4["4"] --- L5["5"] --- L1["1"]
  L8["8"] --- L3["3"] --- L6["6"]
  L7 --- L4 --- L8
  L2 --- L5 --- L3
  L9 --- L1 --- L6
```

- corners have exactly 2 neighbors
- BFS from corner A and from its nearest corner B
- in a grid BFS distance = `rows + cols` moved

```
A at (0, 0), B at (0, side)

a = dist(A) = r + c
b = dist(B) = r + (side - c)

c = (a - b + side) / 2
r = a - c
```

Middle light = the one at `(side / 2, side / 2)`. Here: `5`.

## Part 2

Lights 1, 2, 3 have fixed world coordinates. Find where light 2026 lands.

Rotation, flip and scale are all one linear map `M`:

```
world(p) = w1 + M * (p - l1)

M * u = w2 - w1     u = l2 - l1
M * v = w3 - w1     v = l3 - l1
```

Express `p - l1` in `u` and `v` with Cramer's rule, then map:

```
det     = u.x * v.y - v.x * u.y
along_u = v.y * p.x - v.x * p.y
along_v = u.x * p.y - u.y * p.x

world   = w1 + (along_u * (w2 - w1) + along_v * (w3 - w1)) / det
```

Division at the very end, so it stays in integers. Not divisible = error.

## Rust

- `type Graph = HashMap<u32, HashSet<u32>>`, set so an edge listed twice counts once
- `let [(id1, w1), (id2, w2), (id3, w3)] = anchors else { ... }`, slice pattern
- `Entry::Vacant(slot)` = insert only if not visited, one lookup
