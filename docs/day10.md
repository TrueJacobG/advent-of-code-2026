# Day 10

Every robot sits in its own walled compartment with 1 shelter. Robots never meet.

## Part 1

Robots move one by one. Total = sum of each robot's moves.

1. BFS from each robot -> distance to every shelter
2. pick which robot gets which shelter, cheapest total

```
          S0  S1
robot 0    3   8
robot 1    4   2     best = 3 + 2 = 5
```

Bitmask DP over used shelters. Robot `i` = number of shelters already used.

```mermaid
flowchart LR
  A["used 00<br/>cost 0"] -->|"r0 -> S0, +3"| B["used 01<br/>cost 3"]
  A -->|"r0 -> S1, +8"| C["used 10<br/>cost 8"]
  B -->|"r1 -> S1, +2"| D["used 11<br/>cost 5"]
  C -->|"r1 -> S0, +4"| D
```

## Part 2

One instruction moves all robots. Robot into a wall = stays.

State = position of every robot. Goal = all on a shelter at once.

Plain BFS dies: 12 robots x 17 cells = 17^12 states.

A\* instead:

- `g` = instructions so far
- `h` = guess of what's left, never too high
- always expand the lowest `g + h`

```mermaid
flowchart LR
  A["all pairs of robots"] --> B["exact distance for every pair state<br/>BFS backwards from both sheltered"]
  B --> C["h = max over pairs"]
  C --> D["A* on all robots"]
```

All robots sheltered means every pair is sheltered too, so `h` never overshoots. Pair tables stay small, at most `1151²`.

Runs in under a second.

## Rust

- `BinaryHeap<Reverse<(f, g, robots)>>`, `Reverse` turns the max heap into a min heap
- `encode`/`decode`: positions <-> one number, mixed radix like base 17
- `came_from` + `first_from`: reverse edges in two flat `Vec`s, cheap backwards BFS
