## What does this change?

<!-- A short description of the change and why it is needed. -->

## How did you test it?

<!-- Commands you ran and platforms you tried. -->

## Checklist

- [ ] `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] Plugin libraries are only loaded in the child process
- [ ] A change to the database format bumps `SCHEMA_VERSION` and updates `docs/database-format.md`
- [ ] `CHANGELOG.md` is updated
