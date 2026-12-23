# lsdocs-transform-toc

Part of [lsdocs](https://github.com/lsdocs), a documentation processor
built on an LSP-style protocol, whose parsers, transformers and renderers
are plugins.

`crates/transform-toc` (`lsdocs-transform-toc`, builtin `transform-toc`):
writes each page's table of contents to its metadata (`toc`), which
themes show, and, with `inline = true`, also inserts it into the page.
Sections inside a custom node (an API item a plugin placed, say) are
listed too.
The Python, Node.js and Lua ports in lsdocs-plugin-sdk must render the same
site byte for byte; keep them in step.

Its settings and behavior are described in the lsdocs documentation
(https://lsdocs.github.io, "transform-toc").

## The executable

lsdocs has the plugin built in. The `lsdocs-transform-toc` executable is the same
plugin on its own, for a version other than the one built into lsdocs:
install it with `cargo binstall lsdocs-transform-toc`, `pip install lsdocs-transform-toc` or
`npm install -g @lsdocs/transform-toc`, then use it in place of the
built-in with

```toml
[[plugins]]
name = "transform-toc"
command = ["lsdocs-transform-toc", "run-plugin"]
```

It has no commands of its own; `--version` prints the plugin's version
and protocol version.

## Known limitations

- When a page's first section is not level 1, the `toc` metadata lists
  it while the inline list (kept as before) treats it as the page title.

## TODO

- [ ] One rule for the page title in both the metadata and the inline
      list.
