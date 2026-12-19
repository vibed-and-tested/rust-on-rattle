# Rust on Rattle

**Can [Rattle](https://github.com/anthropics/rattle) prove real Rust code as it is? For 9 of these 20 libraries, yes.**

Rattle is Anthropic's research language where the compiler proves things about your program, down to the machine code. It also reads ordinary Rust. So this repo takes 20 small, widely used Rust libraries, with their code unchanged, and sees how far each one gets.

| Library | Result | What stopped it |
|---|---|---|
| adler2 2.0.1 | ✅ proved | |
| bitflags 2.13.2 | ✅ proved | |
| cfg-if 1.0.5 | ✅ proved | |
| fastrand 2.5.0 | ✅ proved | |
| fnv 1.0.7 | ✅ proved | |
| hex 0.4.3 | ✅ proved | |
| humantime 2.4.0 | ✅ proved | |
| strsim 0.11.1 | ✅ proved | |
| unicode-width 0.2.3 | ✅ proved | |
| byteorder 1.5.1 | 🟡 compiles | `unsafe` slice casts need a proof by hand |
| scopeguard 1.2.0 | 🟡 compiles | `unsafe` reads and an `unsafe impl Sync` need a proof by hand |
| unicode-ident 1.0.27 | 🟡 compiles | `get_unchecked` needs a proof by hand |
| arrayvec 0.7.9 | ❌ doesn't compile | `PartialEq<[T]>` and `PartialEq<str>` aren't supported yet |
| either 1.19.0 | ❌ doesn't compile | impls that name unsized types such as `str` |
| heck 0.5.0 | ❌ doesn't compile | methods that return `Self::Owned` for an unsized `Self` |
| itoa 1.0.19 | ❌ doesn't compile | a cast to the raw slice pointer `*const [u8]` |
| percent-encoding 2.3.2 | ❌ doesn't compile | the raw slice pointer `*const [u8]` |
| shlex 1.3.0 | ❌ doesn't compile | `join` on a `Vec` of `Cow<[u8]>` |
| slab 0.4.12 | ❌ doesn't compile | it overrides `clone_from`, which is final in Rattle |
| smallvec 1.16.7 | ❌ doesn't compile | `union` isn't supported yet |

All 12 that compile print the same as rustc's build in a small test program.

## What "proved" means here

Rattle's compiler gave its verdict on a small program that uses the library, over the whole library. For ordinary Rust without contracts, that is about **memory safety**, carried down to the executable.

It does **not** mean the library is free of bugs:

- A function that returns the wrong answer still passes. Nobody wrote down what the right answer is.
- A panic is allowed, such as for an index that is out of bounds.
- It covers one small program for each library, with the features listed in `Cargo.lock` and `Cargo.toml`, not every way to use it.

Rust already promises memory safety for safe code. What this adds is a proof checked by machine that doesn't rely on rustc being right, and that doesn't take `unsafe` on trust.

**🟡 and ❌ aren't bug reports.** They say what Rattle can't do yet, or where it wants a person to write a proof. Nothing here suggests a fault in any of these libraries.

## How it was done

- The 20 were chosen before any of them was tried: small, widely used, and with no dependencies of their own. None was swapped out afterwards.
- They're downloaded from crates.io with the checksums in `libraries/Cargo.lock`. The only change is that fnv's `lib.rs` is moved into a `src` folder.
- The first run said 4 of 20. It had counted the libraries' own test code, which often needs other packages, and it lacked the compiler's `const_eval` setting. Fixing both gave 9.
- [`check_libraries.py`](check_libraries.py) does everything, and CI fails if any result differs from [`expected.json`](expected.json).

There's also a warm-up: 20 short programs written for this repo, in [`programs`](programs). All 18 without `unsafe` are proved. The two with `unsafe` aren't, one of which has a bug on purpose.

## Run it yourself

Open the latest run under [Actions](../../actions) for the full logs, or fork this repo and push. Locally you need x86-64 Linux with AVX2, Rust, Python 3, [rattleup](https://github.com/mikamika06/rattleup) and [hiss](https://github.com/mikamika06/hiss), and then:

```sh
RATTLE_HOME=~/.rattle python3 check_libraries.py
```

Want another library added? Open an issue.

## Limits

Rattle is a research preview with known holes, and it isn't meant for production. This uses the version of 17 December 2026, in a community build that [setup-rattle](https://github.com/vibed-and-tested/setup-rattle) installs. Newer versions of Rattle or of the libraries may do better or worse.

Unofficial. Not affiliated with Anthropic or with any of the libraries. Written with Claude. MIT licensed.
