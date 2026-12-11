# Day 8

Step `n` takes `n` letters starting at letter `n`, reverses them, appends.

```
seed     a b c d e
step 1   a b c d e | a              take [0..1)  "a"   -> "a"
step 2   a b c d e a | c b          take [1..3)  "bc"  -> "cb"
step 3   a b c d e a c b | e d c    take [2..5)  "cde" -> "edc"
```

Length after step `n` = `seed + n(n+1)/2`.

## Part 1

Short, could just build the string. But the part 2 way works for both.

## Part 2

Start + 10^14. Can't build that.

Every letter past the seed is a copy of an earlier one. Walk back until inside the seed.

```mermaid
flowchart TD
  A["position p"] --> B{"p inside seed?"}
  B -- yes --> E["seed[p]"]
  B -- no --> C["step n that wrote p<br/>offset k = p - length before step n"]
  C --> D["source = 2n - 2 - k"]
  D --> A
```

Why `2n - 2 - k`: step `n` copied letters `n-1 .. 2n-2` in reverse, so offset `k` came from `2n-2-k`.

Example, position 6 in `abcdeacb`: step 2, offset 0 -> source 2 -> `c`.

Each hop goes from about `n²/2` down to about `2n`. A handful of hops per letter.

## Rust

- `step_containing`: guess `n` from `sqrt(2p)`, then nudge up or down, floats are only a hint
- `u64` everywhere, `10^14` fits easily
- `.map(|p| letter_at(&seed, p)).collect()` builds the `String`
