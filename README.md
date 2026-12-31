# lsdocs-transform-toc

Part of [lsdocs](https://github.com/lsdocs), a documentation processor
built on an LSP-style protocol, whose parsers, transformers and renderers
are plugins.

`crates/transform-toc` (`lsdocs-transform-toc`, builtin `transform-toc`):
writes each page's table of contents to its metadata (`toc`), which
themes show, and, with `inline = true`, also inserts it into the page.
Sections inside a custom node (an API item a plugin placed, say) are
listed too.

A custom node is listed itself if it has a `toc` attribute and its first
child is an `object_target` or `anchor`, which links go to:

```json
{ "toc": { "title": "Point", "name": "geo::Point", "kind": "struct" } }
```

`title` is required; `name` (its full name) and `kind` (what it is) are
not. In the metadata, a section is `{id, title, level, children}`; such a
node is `{id, title, children}`, with `name` and `kind` if given. The
inserted list holds sections only. Such nodes are listed wherever they
are; sections in an admonition, a quote or the like are not.

`depth` is about headings only: a section too deep for it is left out, and
the nodes with a `toc` attribute in it are listed in its place.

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
