# Learned

## From Kotlin to Rust?

### zipWithNext

```kotlin
val values = listOf(1, 2, 3, 4)

val pairs = values.zipWithNext { current, next ->
    "$current -> $next"
}
```

```rust
let values = vec![1, 2, 3, 4];

// vanilla
for pair in values.windows(2) {
    println!("{} -> {}", pair[0], pair[1]);
}

// itertools
for (current, next) in values.iter().tuple_windows() {
    println!("{current} -> {next}");
}

let pairs: Vec<String> = values
    .windows(2)
    .map(|w| format!("{} -> {}", w[0], w[1]))
    .collect();
```

### Prepend to a list (`listOf(0) + list`)

```kotlin
val path = listOf(0) + waypoints
```

```rust
// vec!: Rust has no `+` for vectors
let mut path = vec![0];
path.extend_from_slice(&waypoints);

// iterators: one expression
let path: Vec<usize> = std::iter::once(0).chain(waypoints.iter().copied()).collect();
```
