# Learn Rust by building a database

This course follows *Programming Rust*, 2nd edition (the PDF in this folder). You read all
23 chapters in order and, as you go, build one program: **Cinder**, a key-value database.

It starts as four functions. By the end it survives crashes, serves many clients at once,
and can be used from C. A database needs nearly everything the book teaches, so you use
each feature because the program needs it.

The course assumes that you can already program in some other language. You don't need to
know C, C++ or systems programming.

## How each stage works

1. **Read** the listed pages. Type in the examples that surprise you, and break them.
2. **Warm up** with small exercises in `warmups/`.
3. **Build** the next version of Cinder, until its tests pass.
4. **Explain** the listed questions aloud or in writing, without the book. If you can't,
   reread those pages. This is the best check that you understood, not just finished.
5. **Review**: say "review stage N" to Claude. Fix what it finds, then commit.

Stage 1's exercises and tests are ready. For later stages, say "start stage N", and Claude
writes them to fit the code you have by then.

Three habits matter most:

- **Write the code yourself.** Turn off AI completion in your editor (keep rust-analyzer).
  `CLAUDE.md` tells Claude to give hints, not solutions.
- **Read the whole compiler error** before changing anything. `rustc --explain E0382`
  gives a longer explanation. Log the instructive ones in `PROGRESS.md`.
- **Avoid escaping with `.clone()`.** It is sometimes right, but first be able to say who
  owns the value and why borrowing doesn't work.

All page numbers are **PDF pages**, the number that your PDF viewer shows.

## The stages

| Stage | Chapters | PDF pages | Cinder gains |
|---|---|---|---|
| 0 Setup and tour | 1–2 | 13–79 | nothing yet |
| 1 Types, ownership, borrowing | 3–5 | 80–207 | get, set and remove, as functions |
| 2 Errors, modules, a real program | 6–8 | 208–318 | an interactive prompt |
| 3 Structs, enums, patterns | 9–10 | 319–383 | `Store` and `Command` types |
| 4 Traits and generics | 11–13 | 384–493 | swappable storage engines |
| 5 Closures and iterators | 14–15 | 494–589 | scans and filters |
| 6 Collections and text | 16–17 | 590–714 | ordered index, expiry, quoting |
| 7 Files | 18 | 715–754 | crash-safe storage on disk |
| 8 Threads | 19 | 755–819 | a server with many clients |
| 9 Async | 20 | 820–906 | an async server, publish/subscribe |
| 10 Macros and unsafe code | 21–22 | 907–1002 | a command macro, an arena |
| 11 Foreign functions | 23 | 1003–1043 | a C library |
| 12 Capstone | all | | your own project |

Stages 1, 4 and 7 are the hardest. If you want to stop early, the end of Stage 8 is a good
place: you will have covered what most everyday Rust uses, apart from async.

---

### Stage 0: Setup and tour

**Read** 13–79. Chapter 2 moves fast and uses features that aren't explained until later.
Aim to recognise them, not to master them.

**Build**
- Run `git init` here and commit. The PDF is already ignored.
- Run `cargo new tour` and type in the GCD program with its tests (25–34).
- Do the same for the Mandelbrot plotter (45–69), and compare debug and `--release` speed.
  Read the web server and the find-and-replace tool without typing them in.

**Done when** both programs run and you have broken each in two ways and read the errors.

### Stage 1: Types, ownership, borrowing

**Read** 80–207. Go slowly from 126: Chapters 4 and 5 are the heart of Rust. Draw the
memory diagrams yourself.

**Warm up**
- `cargo test -p warmups s1_types`, then `s1_ownership`, then `s1_borrowing`.
- `warmups/broken/`: seven tiny programs. Write down your prediction *before* compiling.
  Not all of them are broken.

**Build** the four functions in `cinder/src/lib.rs`. The tests are in `cinder/tests/stage1.rs`.

**Explain**
- What happens in memory on `let b = a;` for a `String`? For an `i32`? Why the difference?
- Why may you have many `&T` or one `&mut T`, but not both? Give a bug this prevents.
- What does `'a` in `get` promise, and to whom? Does it change how long anything lives?
- When would you take `&str`, `String` or `&String` as a parameter?

**Done when** `cargo test` passes with no `.clone()` in `cinder/src`.

### Stage 2: Errors, modules, a real program

**Read** 208–318. Don't skim Chapter 7.

**Build**
- A binary with a prompt: `set k v`, `get k`, `del k`, `list`, `quit`.
- A `CinderError` type covering bad commands and I/O. Implement `Display` and
  `std::error::Error` by hand (262–263), without `thiserror`.
- Split the library into modules. Keep `main` thin: it only connects input to the library.
- Write docs with doc-tests on public functions, and one test that runs the real binary.

**Explain**
- When is `panic!` right, and when `Result`? What exactly does `?` do?
- What is the difference between a package, a crate and a module?

**Done when** no input can panic the program, `cargo doc` output reads well, and
`cargo clippy --all-targets -- -D warnings` is clean. Keep clippy clean from here on.

### Stage 3: Structs, enums, patterns

**Read** 319–383.

**Build**
- A `Store` struct that owns the data and has methods. Its fields are private.
- `enum Command`, with data in each variant, and `parse(&str) -> Result<Command, _>`.
- Execute commands with one `match` and no `_` arm. Then add an `append` command and let
  the compiler find every place to update.
- Count reads in `get(&self)` using `Cell` (343).
- Separately, type in the binary tree (380) and add `contains` and `len`.

**Explain**
- How do enums make invalid states impossible to represent? Show one in your code.
- When do you choose `self`, `&self` or `&mut self`?
- What does `RefCell` check, when, and what happens if the check fails?

**Done when** nothing outside the parser compares strings to decide what to do.

### Stage 4: Traits and generics

**Read** 384–493. Read Chapter 11 twice: once before building, once after.

**Build**
- `trait Engine` with `get`, `set` and `remove`. Give it two implementations: your vector
  and a `HashMap`. Write one generic test suite and run it on both.
- `Store<E: Engine>`. Then write a version that uses `Box<dyn Engine>`, chosen by a
  command-line flag. Keep one, and write down why.
- `From` conversions, so that `?` turns other errors into `CinderError`.
- `Default`, `Drop` (log on close), and lookups by `&str` through `Borrow` (480).
- A `ByteSize` type with `Add`, `AddAssign`, `Ord` and `Display`, for reporting usage.

**Explain**
- What do generics and trait objects each cost, at compile time and at run time?
- Associated type or generic parameter: how do you choose?
- Why can't you implement someone else's trait for someone else's type?
- What do `Deref`, `AsRef` and `Borrow` each promise?

**Done when** adding a third engine changes no existing code except the flag.

### Stage 5: Closures and iterators

**Read** 494–589. Use 539–581 as a reference; try each adapter once.

**Build**
- `iter()` on engines, through your own iterator type for at least one of them (582).
- `scan(prefix)` and `filter(predicate)`, which are lazy and chainable. Use `impl Trait`.
- `on_change(callback)`, which stores closures that run after each write (515).
- Rewrite your older loops as iterator chains. Keep only the ones that read better.

**Explain**
- `Fn`, `FnMut`, `FnOnce`: which does a given closure implement, and what decides it?
- Why does an adapter chain do nothing until it is consumed?
- What is the difference between `iter`, `iter_mut` and `into_iter`?

**Done when** `scan("user:").take(10)` stops early, and a test proves it.

### Stage 6: Collections and text

**Read** 590–714.

**Build**
- A `BTreeMap` engine, in which `scan` uses a range and doesn't visit every key.
- Expiry: `set k v ttl 30`, with a `BinaryHeap` of deadlines. Overwriting a key must
  cancel its old deadline. Pass the time in, so that tests never sleep.
- Quoted values with escapes: `set k "two words\n"`. Return `Cow<str>` (683), so that text
  without escapes isn't copied.
- `find` with `*` and `?` patterns, matched by hand and correct for non-ASCII text.
- `stats`: the most common key prefixes, using the entry API (630).

**Explain**
- Why can't you write `s[0]` on a `String`? What are you really asking for?
- Which collection for: lookup, ordered ranges, a queue, "smallest first"?

**Done when** tests cover emoji and Chinese keys, and an expired key can never be read.

### Stage 7: Files, a database that survives crashes

**Read** 715–754.

**Build** a log engine: writes are only ever added to the end of a file, and an in-memory
index maps each key to its position. The format, with little-endian integers:

```
crc32 (u32) | key length (u32) | value length (u32) | key bytes | value bytes
```

- The checksum covers everything after itself. A value length of `u32::MAX` marks a deletion.
  Use the `crc32fast` crate.
- On opening, replay the log to rebuild the index. A record cut short at the end of the
  file is the result of a crash: discard it and continue. A bad checksum earlier in the
  file is corruption: return an error that gives the position.
- `get` reads the value from disk, not from memory.
- `compact` writes live records to a new file, syncs it, renames it over the old one, and
  syncs the directory.
- Expiry must survive a restart: decide how to extend the format.
- Serve one client at a time over TCP (751), one text command per line.

**Explain**
- What is safe on disk after `write`, after `flush`, and after `sync_all`?
- What is lost if the machine stops at each step of `compact`?
- A damaged length field can look like a cut-off record. What does your code do?

**Done when** a test truncates a log at *every* byte position, and each time it reopens
with exactly the records that were complete.

### Stage 8: Threads, a server

**Read** 755–819.

**Build**
- A thread pool, written by you, using channels and `Mutex`. It shuts down cleanly.
- The TCP server on that pool, with a shared engine. Try `Mutex`, then `RwLock`.
- Compaction on a background thread, started by a channel message.
- Metrics in atomics, and a load generator that reports requests per second.

**Explain**
- What do `Send` and `Sync` mean? Why isn't `Rc` either of them?
- Where could your server deadlock? What rule prevents it?
- What does a poisoned mutex tell you, and what do you do about it?

**Done when** a test with many concurrent clients loses no writes, and you have
measured `Mutex` against `RwLock` and can explain the result.

### Stage 9: Async

**Read** 820–906. Understand the ideas, but write your code with `tokio` (see below).

**Build**
- Your own `block_on` (890), and a small timer future with a hand-written `poll`.
- A `tokio` server using the same protocol and the same library. Run disk access through
  `spawn_blocking`.
- `subscribe prefix` and `publish`, on a broadcast channel. Decide what happens to a
  subscriber that can't keep up.
- Timeouts and graceful shutdown. Run your load generator against both servers.

**Explain**
- What does an `async fn` return, and what happens if you never await it?
- What does a waker do? Why does `Pin` exist?
- Why must you not hold a `std` mutex guard across an `.await`?
- When would you choose threads instead?

**Done when** 1,000 idle connections cost little, and a slow one can't block the others.

### Stage 10: Macros and unsafe code

**Read** 907–1002.

**Build**
- A `commands!` macro that generates the `Command` enum, its parser and its help text from
  one table. Then decide honestly whether it beats the code it replaced.
- Type in `GapBuffer` (987) and understand each line.
- An `Arena` that stores many keys in large blocks and returns `&str` tied to the arena.
  Every `unsafe` block gets a `// SAFETY:` comment that says why it is sound.
- Run its tests under Miri, which detects undefined behaviour. This needs nightly Rust:
  `rustup toolchain install nightly --component miri`, then `cargo +nightly miri test`.

**Explain**
- What does `unsafe` let you do, and which rules still apply?
- Who is responsible for an `unsafe fn`'s contract? For an `unsafe` block?
- Can safe code misuse your arena? Convince a sceptic.

**Done when** Miri passes, and also catches a bug that you put in on purpose.

### Stage 11: Calling C, and being called from C

**Read** 1003–1043.

**Build**
- A C interface: open, get, set, free and close, with an opaque handle and error codes.
  Build it as a `cdylib` with a header file.
- A C program that uses it. Panics must not cross into C (`catch_unwind`).
- In the other direction, call one C library function from Rust behind a safe wrapper.

**Explain**
- Who frees each pointer that crosses the boundary?
- Why does a type need `#[repr(C)]`?

**Done when** the C program runs without errors under `clang -fsanitize=address`.

### Stage 12: Capstone

Build something new with no stage plan, no hints and a short design note that you write
first. Choose what you would really use. Some that suit Rust:

- a `grep`-like search tool that uses all cores and respects `.gitignore`
- an interpreter for a small language, with garbage collection or a bytecode VM
- a terminal app, such as a log viewer or file manager
- replication for Cinder: a second server that follows the first

Also make one small contribution to an open-source Rust project. Reading unfamiliar code
and passing its review teaches things that no course can.

## Are you proficient?

You are when you can honestly tick these, without help:

- [ ] I predict most borrow checker errors before compiling, and fix the rest by changing
      the design, not by adding clones.
- [ ] I can design a library's public types and errors, and defend each choice.
- [ ] I choose between generics and `dyn`, and between threads and async, for stated reasons.
- [ ] I can read the source of a popular crate and explain how it works.
- [ ] I can write a small unsafe abstraction and argue that it is sound.
- [ ] I measure before I optimise.
- [ ] I finished the capstone without following a tutorial.

## Where the book is out of date

The book is from June 2021. You have Rust 1.101 and the 2024 edition. The ideas all still hold,
but some details have changed:

| Stage | PDF page | The book | Now |
|---|---|---|---|
| 0 | 36 | old `actix-web` version | read this example; its API has since changed |
| 0, 8 | 65 | `crossbeam` for scoped threads | `std::thread::scope` |
| 0, 8 | 74, 708, 817 | `lazy_static!` | `std::sync::LazyLock` |
| 2 | 218 | `if let` only | also `let … else`, and `if let … && …` chains |
| 4 | 336 | no const generics | `struct Buf<const N: usize>`; read about it online |
| 6 | 616 | `rand::thread_rng()` | `rand::rng()` |
| all | 687 | `println!("{}", x)` | `println!("{x}")` also works |
| 8 | 817 | `Mutex::new` can't be used in a `static` | it can |
| 9 | 820 on | `async-std` | discontinued; use `tokio` |
| 9 | 831 | async trait methods need a crate | built in, but not for `dyn` traits |
| 10 | 955 | an `unsafe fn` body is all unsafe | write `unsafe {}` blocks inside it too |
| 10 | 288 | references to `static mut` | rejected by default; use atomics or a lock |
| 11 | 1010 | `extern { … }` | `unsafe extern "C" { … }` |
| 11 | | exporting to C is not covered | mark each function `#[unsafe(no_mangle)] pub extern "C"` |

If an example doesn't compile, this is a likely reason. Creating the crate with
`edition = "2021"` fixes some cases. Ask Claude about the rest.

Useful alongside the book: `rustup doc --std` (offline standard library docs), the
[Edition Guide](https://doc.rust-lang.org/edition-guide/), and
[Rust by Example](https://doc.rust-lang.org/rust-by-example/).
