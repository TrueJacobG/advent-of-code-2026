# Day 1

## Part 1

Count each ID. Take the 3 most common. Multiply.

```mermaid
flowchart LR
  A["5 5 5 7 7 9 2"] --> B["counts<br/>5:3 7:2 9:1 2:1"]
  B --> C["sort by count desc<br/>5 7 2 9"]
  C --> D["first 3<br/>5 * 7 * 2 = 70"]
```

- `HashMap<u64, u64>`, ID -> count
- tie on count: smaller ID first, so the answer is stable

## Part 2

Same counts, sorted ascending. First 3 again.

## Rust

- `*counts.entry(id).or_insert(0) += 1`
- `sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)))`, compare count, then ID
- `.take(3).product()`

O(n log n), the sort.
