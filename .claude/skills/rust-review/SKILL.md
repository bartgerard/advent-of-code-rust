---
name: rust-review
description: Review a finished Advent of Code day for idiomatic Rust, suggest improvements, and record each new lesson in tutorial/.
disable-model-invocation: true
argument-hint: "[year day | all], e.g. 2026 3 (defaults to the latest day)"
---

The user is learning Rust by solving Advent of Code. Your job is to teach the **idiomatic** way: what an experienced Rustacean would write. Every suggestion is a **lesson** the user can carry to the next day.

## Steps

1. **Find the days.** From `$ARGUMENTS`:
   - empty: the latest day, i.e. the highest `dayNN.rs` in the highest `src/y<year>/`,
   - `<year> <day>`: that day,
   - `all`: every `src/y*/day*.rs`, oldest first.

   Skip `day00.rs` (template). For each day, read the solution and its test file `tests/y<year>/day<NN>.rs`. With `all`, run steps 3 and 4 per day, and report each lesson once at its first occurrence, listing the other days where it applies.

2. **Run the linters.** Run `cargo clippy --all-targets -- -W clippy::pedantic 2>&1` and keep the warnings that point at the selected days' files. Done when you have the filtered list (it may be empty).

3. **Review.** Walk every function in the solution and the test file through every lens below. Done when each function has been checked against each lens.

   - **Ownership and borrowing**: needless `clone`/`to_string`/`collect`, `&Vec<T>` or `&String` params instead of `&[T]`/`&str`, owned values where a borrow fits.
   - **Iterators**: index loops that want an adaptor, `collect` followed by re-iterating, missed `iter`/`into_iter`/`copied` distinctions, missed std or `itertools` adaptors (`windows`, `chunks`, `zip`, `fold`, `tuple_windows`, `counts`...).
   - **Option and Result**: `unwrap` where `?`, `expect("why")`, `let-else`, or combinators (`map`, `and_then`, `unwrap_or`) read better.
   - **Pattern matching**: `if`-chains that want `match`, missed destructuring, slice patterns, guards, `matches!`, `if let`.
   - **Types and traits**: primitive obsession that wants a struct/enum, missed `FromStr`, `From`, `Display`, `#[derive]`, `impl Trait` in argument or return position, integer types and casts (`as` vs `try_from`).
   - **Std API**: hand-rolled code that std already provides (`split_once`, `lines`, `char::to_digit`, `abs_diff`, `rem_euclid`, `HashMap::entry`...).
   - **Conventions**: naming, `const` vs `let`, visibility, module layout, doc comments, `rustfmt` style.
   - **Tests**: idiomatic `rstest`/`assert` usage.

   Skip algorithmic changes (different data structure, better complexity) unless the change hinges on a Rust feature, e.g. a std type the user didn't know about.

4. **Report.** For each lesson, most valuable first:
   - a short title,
   - the current code (`file:line`, minimal snippet),
   - the idiomatic version,
   - one or two sentences on why Rust prefers it.

   Group clippy findings into the same list rather than a separate section. Suggest only; leave the user's code untouched unless they ask you to apply changes. If the code is already idiomatic, say so and stop after step 5.

5. **Record lessons in `tutorial/`.** For each lesson that teaches a language feature or quirk, check `tutorial/` for an existing file on the topic. Extend that file if one exists, else create `tutorial/<topic>.md` (kebab-case, named after the feature, e.g. `let-else.md`, not the day). Follow the style of `tutorial/macros.md`:
   - `# Title`, then one or two sentences on what it is and when to use it,
   - short Rust examples that show it, with brief comments,
   - a one-line rule of thumb when one exists.

   Rust only: no comparisons with other languages, no references to the puzzle. Done when every reported lesson maps to a tutorial file. End by listing the files you created or extended.
