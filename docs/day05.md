# Day 5

## Part 1

Every display value is a node. Every button is an edge. BFS from 0, 3 layers deep.

Own example, buttons `[1] [*2] [bksp]`:

```mermaid
flowchart LR
  v0["0"] -->|"[1]"| v1["1"]
  v1 -->|"[1]"| v11["11"]
  v1 -->|"[*2]"| v2["2"]
  v11 -->|"[1]"| v111["111"]
  v11 -->|"[*2]"| v22["22"]
  v2 -->|"[1]"| v21["21"]
  v2 -->|"[*2]"| v4["4"]
```

Layer 0: `0`. Layer 1: `1`. Layer 2: `11 2`. Layer 3: `111 22 21 4`. Sum of all seen.

- `seen` set: a value is visited once
- `frontier`: values found in the last layer, only those get expanded

## Part 2

No press limit, screen max 4 digits.

- a press that goes over 9999 does nothing, same value, already seen
- at most 10000 values, BFS ends when the frontier is empty

Same `reachable_sum`, other limits:

```
part 1  reachable_sum(buttons, 3,          u64::MAX)
part 2  reachable_sum(buttons, usize::MAX, 9999)
```

## Rust

- `enum Button` + `match` in `press`, one arm per button kind
- `Button::Append(n) if value == 0`, a match guard
- `digits_to_number` folds the digit string, so no `parse().unwrap()`
- `format!("{value:o}")` is octal
