# study-core

The shared types of the script engines and their hosts. See [README.md](README.md) for an example.

## Rules

1. Do not add a dependency on Plotwick or on an interpreter.
2. A change to a public type can break thinkscript, pinescript, and plotwick. Run the tests of all of them.

## Checks

Run these commands before each commit:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Style

- Write comments, documents, and commit messages in simple, short sentences with American English spelling. Use the active voice.
- Start each module with a `//!` comment that gives its purpose.
- Give a test a name that states the behavior.
- Use the form `type: subject` for a commit. In the body, give the reason for the change.
