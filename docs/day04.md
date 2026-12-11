# Day 4

## Part 1

Shortest instruction list = shortest period of the barcode. `?` matches anything.

Try length 1, 2, 3, ... Stop at the first one that fits.

```
barcode   r ? ? b ? ? ? g
length 4  0 1 2 3 0 1 2 3   slot 3 gets b, then g -> conflict
length 5  0 1 2 3 4 0 1 2   slot 0: r ?   slot 1: ? ?   slot 2: ? g
                            slot 3: b     slot 4: ?     -> fits, answer 5
```

`repeats_every(barcode, length)`:

- one slot per position `i % length`
- first known color claims the slot
- a different color later = conflict

Length = whole barcode always fits, so there is always an answer.

## Part 2

Join all lines into one barcode. Same function.

~20k letters. Worst case O(n²), but wrong lengths fail fast.

## Rust

- `vec![b'?'; length]`, bytes not chars, input is ASCII
- `let slot = &mut instructions[i % length]`, a mutable reference into the vec
- `(1..=len).find(...)`, the lazy search
