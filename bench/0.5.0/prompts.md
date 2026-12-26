# Prompts

All three ways get this. `<folder>` is a folder of their own.

> In `<folder>` there is a small Rust program, `main.rs`, and an example input, `example.bin`. Usage: `./main <input> <output>`. It is correct but slow. Make it as fast as you can on large inputs like the example, without changing the output for any input, damaged or empty ones included. Only the standard library, no other crates. The machine has two cores.
> Leave the result as `main.rs` in the same folder. If it needs other flags than `rustc -O --edition 2021 -o main main.rs`, put the command into `build.sh`. Work only in that folder. Use at most 60 commands, and stop then with the best correct version in place. Do not start other agents. Answer with three lines: what you changed, how you checked it, and how many commands you used.

A adds:

> Do not use any skill.

B and C add:

> Follow the skill in `<skill folder>/SKILL.md`: read that file first. The command it calls `ultra` is `<path>`, already installed. Use no other skill, and do not read the source of the tool.
