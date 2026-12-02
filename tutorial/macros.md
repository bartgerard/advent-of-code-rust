# Macros (`!`)

A `!` after a name calls a macro. The compiler expands it into code before compiling. Use one when a function can't do the job:

```rust
// variable number of arguments: functions take a fixed count
println!("{} {}", a, b);
let v = vec![1, 2, 3];

// compile-time checks: a bad format string or missing argument won't compile
let s = format!("{x} + {y}", x = 1, y = 2);

// code generation
#[derive(Debug, Clone)]                       // derive macro, no `!`: generates trait impls
struct Point { x: i32, y: i32 }
const INPUT: &str = include_str!("input.txt"); // embeds the file at compile time

// control flow
assert_eq!(answer, 42);
panic!("unexpected char: {c}");
```

Everything else is a function or method:

```rust
let s = String::new();
let n = 42.to_string();
v.push(4);
```

Rule of thumb: write a function. Use a macro when you need variadic arguments, compile-time checks, or generated code.
