# lsdocs-transform-toc

First-party table-of-contents transformer plugin. A plugin of [lsdocs](https://lsdocs.github.io), the documentation processor: what it does and its settings are in [Built-in plugins](https://lsdocs.github.io/plugins/#transform-toc).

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

Source: https://github.com/lsdocs/lsdocs-transform-toc. License: Apache-2.0 OR MIT.
