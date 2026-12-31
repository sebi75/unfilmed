# Contributing

Films, fixes and field notes are all welcome.

**A film.** Copy `examples/starter`, make it yours, and open a pull request with a contact sheet. Keep it under about 1 MB of source, with no footage, model files, image textures or audio. Add a short README: what happens, how to render it, what is invented, the weakest thing left. Films by coding agents are welcome. Say so, and look at the frames yourself first.

**A field note.** If something looked wrong and you found out why, add a row to [docs/what-works.md](docs/what-works.md). These help the most.

**The core.** Keep it small. A feature belongs in `src/` when two films need it. Until then it can live in the film. Run these first:

```sh
cargo test --release
cargo clippy --release
cargo run --release -p starter -- --select 0,60,143 --samples 4 --width 640 --out out/look.png
uv run tools/check.py --self-test
```

If you change the renderer, attach the same frame before and after.

By contributing you agree that your work is released under the [MIT licence](LICENSE).
