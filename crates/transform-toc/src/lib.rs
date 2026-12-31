//! First-party table-of-contents transformer plugin.
//!
//! Collects each document's section tree and writes it to the document's
//! `toc` metadata: `[{id, title, level, children}]`, for themes to show. A
//! first section with a level 1 heading is the page title and is left out
//! (its subsections are listed in its place, followed by any later
//! top-level sections). Sections inside a custom node (what a plugin puts in
//! a page, such as an API item) are listed where the node is; those inside
//! other nodes (an admonition, a quote) are not.
//!
//! A custom node is listed itself, among the sections beside it, if it asks
//! for it with a `toc` attribute:
//!
//! ```json
//! { "toc": { "title": "Point", "name": "geo::Point", "kind": "struct" } }
//! ```
//!
//! `title` is required; `name` (its full name) and `kind` (what it is) are
//! not. Its first child must be an `object_target` or `anchor`: links go
//! there. Its entry is `{id, title, name, kind, children}`: no `level`, and
//! `name` and `kind` only if given. A node without a title or an anchor is
//! treated as any other custom node: what is in it is listed in its place.
//! Nodes that ask for it are listed wherever they are, also in an
//! admonition or a quote.
//!
//! With `inline = true` it also inserts a nested list of links to the
//! sections (never to marked nodes) into the document's first section, right
//! after its title.
//! Documents with nothing to list are left alone.
//!
//! Settings (`.config/lsdocs/<name>/settings.toml`): `depth` is the
//! deepest heading level listed (default 3). It is about headings only: a
//! section too deep for it is left out, and the marked nodes in it are listed
//! in its place. `inline` also inserts the list into the page (default
//! `false`).

use lsdocs_plugin_sdk::doctree::Document;
use lsdocs_plugin_sdk::doctree::{
    Custom, Link, List, ListItem, Node, Paragraph, Section, plain_text, text,
};
use lsdocs_plugin_sdk::hooks::{DocumentOutput, Hook, Rewrite, RewriteDocument};
use lsdocs_plugin_sdk::protocol::{Defines, NodeDefinition, Stage};
use lsdocs_plugin_sdk::{Context, Kind, Plugin, PluginResult};
use serde_json::{Map, Value, json};

/// The plugin, as registered with the host.
pub fn plugin() -> Plugin {
    Plugin::new("transform-toc", env!("CARGO_PKG_VERSION"))
        .settings(|c| {
            lsdocs_plugin_sdk::config::settings_toml_keys(
                c,
                &[
                    ("depth", lsdocs_plugin_sdk::config::Kind::Integer),
                    ("inline", lsdocs_plugin_sdk::config::Kind::Bool),
                ],
            )
        })
        // The hook inserts `custom:toc` nodes.
        .defines(|_| Defines {
            nodes: vec![NodeDefinition {
                name: "custom:toc".into(),
                ..NodeDefinition::default()
            }],
            ..Defines::default()
        })
        .hook(
            // Reads the section tree and the anchors of marked nodes (a page
            // of those may have no heading, and only pages with a node kind
            // read here are sent); writes the `toc` metadata and, with
            // `inline = true`, the nodes of the inserted list (declared
            // either way: it only adds ordering).
            Hook::document("toc", Stage::Layout)
                .reads_nodes([
                    Kind::Section,
                    Kind::Heading,
                    Kind::ObjectTarget,
                    Kind::Anchor,
                ])
                .writes_metadata(&["toc"])
                .writes_nodes([
                    Kind::List,
                    Kind::ListItem,
                    Kind::Paragraph,
                    Kind::Link,
                    Kind::Text,
                ])
                .writes_custom(&["toc"]),
            Toc,
        )
        .cacheable()
}

/// The table-of-contents hook.
#[derive(Debug, Clone, Copy, Default)]
pub struct Toc;

impl RewriteDocument for Toc {
    async fn run(
        &self,
        document: &mut Document,
        _out: &mut DocumentOutput<Rewrite>,
        ctx: &Context,
    ) -> PluginResult<()> {
        let depth = ctx
            .settings()
            .get("depth")
            .and_then(Value::as_u64)
            .unwrap_or(3);
        let mut items = entries(&document.children, depth, true);
        // The page title (a level 1 first section) is not an entry.
        if let Some(at) = items.iter().position(|entry| entry.get("level").is_some())
            && items[at]["level"] == 1
        {
            let children = items[at]["children"].as_array().cloned();
            items.splice(at..=at, children.unwrap_or_default());
        }
        if !items.is_empty() {
            document.metadata.insert("toc".into(), Value::Array(items));
        }
        // The inline list holds sections only, without the first one,
        // whatever its level is.
        if let Some((first, rest)) = entries(&document.children, depth, false).split_first() {
            let mut items = first["children"].as_array().cloned().unwrap_or_default();
            items.extend(rest.iter().cloned());
            let inline = ctx
                .settings()
                .get("inline")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let title_section = document.children.iter_mut().find_map(|n| match n {
                Node::Section(s) => Some(s),
                _ => None,
            });
            if inline
                && !items.is_empty()
                && let Some(section) = title_section
            {
                let at = usize::from(matches!(section.children.first(), Some(Node::Heading(_))));
                section.children.insert(at, toc_node(&items));
            }
        }
        Ok(())
    }
}

/// The sections among `nodes`, and in custom nodes among them, as
/// `{id, title, level, children}` entries, leaving out sections whose title
/// is deeper than `depth`. With `marked`, also the custom nodes that ask for
/// it, as `{id, title, name, kind, children}`; those in a section that is
/// left out, or in any other node, take its place.
fn entries(nodes: &[Node], depth: u64, marked: bool) -> Vec<Value> {
    let mut found = Vec::new();
    for node in nodes {
        match node {
            Node::Section(section) => match section_entry(section, depth, marked) {
                Some(entry) => found.push(entry),
                None if marked => found.extend(only_marked(&section.children)),
                None => {}
            },
            Node::Custom(custom) => {
                let children = entries(&custom.children, depth, marked);
                match marked.then(|| marked_entry(custom)).flatten() {
                    Some(mut entry) => {
                        entry.insert("children".into(), Value::Array(children));
                        found.push(Value::Object(entry));
                    }
                    None => found.extend(children),
                }
            }
            other if marked => found.extend(only_marked(other.children())),
            _ => {}
        }
    }
    found
}

/// The entries of the marked nodes among `nodes`, in what is not listed
/// itself: no section there is, as none is shallow enough.
fn only_marked(nodes: &[Node]) -> Vec<Value> {
    entries(nodes, 0, true)
}

/// A section's entry, unless its title is deeper than `depth` or it has no
/// id or title.
fn section_entry(section: &Section, depth: u64, marked: bool) -> Option<Value> {
    let id = section.id.as_ref()?;
    let (Node::Heading(heading), children) = section.children.split_first()? else {
        return None;
    };
    if u64::from(heading.level) > depth {
        return None;
    }
    Some(json!({
        "id": id,
        "title": plain_text(&heading.children),
        "level": heading.level,
        "children": entries(children, depth, marked),
    }))
}

/// The entry, without its children, of a custom node whose `toc` attribute
/// asks for one: it needs a title, and an anchor as its first child.
fn marked_entry(custom: &Custom) -> Option<Map<String, Value>> {
    let toc = custom.attrs.get("toc")?;
    let title = toc.get("title")?.as_str()?;
    let id = custom.children.first()?.anchor_id()?;
    let mut entry = Map::new();
    entry.insert("id".into(), json!(id));
    entry.insert("title".into(), json!(title));
    for key in ["name", "kind"] {
        if let Some(value) = toc.get(key).and_then(Value::as_str) {
            entry.insert(key.into(), json!(value));
        }
    }
    Some(entry)
}

/// A `custom:toc` node wrapping a nested list of links.
fn toc_node(entries: &[Value]) -> Node {
    Node::Custom(Custom {
        kind: "toc".into(),
        children: vec![list(entries)],
        ..Custom::default()
    })
}

/// A list of links to `entries`, with each entry's children nested inside
/// its item.
fn list(entries: &[Value]) -> Node {
    let items = entries
        .iter()
        .map(|entry| {
            let id = entry["id"].as_str().unwrap_or_default();
            let title = entry["title"].as_str().unwrap_or_default();
            let mut children = vec![Node::Paragraph(Paragraph {
                children: vec![Node::Link(Link {
                    url: format!("#{id}"),
                    children: vec![text(title)],
                    ..Link::default()
                })],
                ..Paragraph::default()
            })];
            let nested = entry["children"].as_array().cloned().unwrap_or_default();
            if !nested.is_empty() {
                children.push(list(&nested));
            }
            ListItem {
                children,
                ..ListItem::default()
            }
            .into()
        })
        .collect();
    Node::List(List {
        children: items,
        ..List::default()
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;
    use lsdocs_plugin_sdk::doctree::{Anchor, BlockQuote, Heading, ObjectTarget};
    use lsdocs_plugin_sdk::protocol::InitializeParams;
    use lsdocs_plugin_sdk::testing;

    /// The declaration as written down in the PR description: a later change
    /// shows as a diff here.
    #[test]
    fn declares_hooks() {
        let plugin = plugin();
        let setup = plugin.setup(&InitializeParams::default()).unwrap();
        let caps = plugin.capabilities_for(&setup);
        assert_eq!(
            serde_json::to_value(&caps.hooks).unwrap(),
            json!([{
                "id": "toc",
                "scope": "document",
                "stage": "layout",
                "reads": [
                    { "node": "section" },
                    { "node": "heading" },
                    { "node": "object_target" },
                    { "node": "anchor" },
                ],
                "writes": [
                    { "metadata": "toc" },
                    { "node": "list" },
                    { "node": "list_item" },
                    { "node": "paragraph" },
                    { "node": "link" },
                    { "node": "text" },
                    { "node": "custom:toc" },
                ],
            }])
        );
        assert_eq!(
            serde_json::to_value(&caps.defines).unwrap(),
            json!({ "nodes": [{ "name": "custom:toc" }] })
        );
    }

    fn section(level: u8, id: &str, children: Vec<Node>) -> Node {
        let mut all = vec![Node::Heading(Heading {
            level,
            children: vec![text(id.to_uppercase())],
            ..Heading::default()
        })];
        all.extend(children);
        Node::Section(Section {
            id: Some(id.into()),
            children: all,
            ..Section::default()
        })
    }

    #[test]
    fn sections_in_custom_nodes_are_listed() {
        use lsdocs_plugin_sdk::doctree::Admonition;
        let custom = |children| {
            Node::Custom(Custom {
                kind: "api-item".into(),
                children,
                ..Custom::default()
            })
        };
        let page = section(
            1,
            "page",
            vec![
                custom(vec![custom(vec![section(2, "helpers", vec![])])]),
                Node::Admonition(Admonition {
                    children: vec![section(2, "hidden", vec![])],
                    ..Admonition::default()
                }),
                section(2, "after", vec![]),
            ],
        );
        let entry =
            |id: &str| json!({ "id": id, "title": id.to_uppercase(), "level": 2, "children": [] });
        assert_eq!(
            entries(&[page], 3, true)[0]["children"],
            json!([entry("helpers"), entry("after")])
        );
    }

    /// Item titles of a list, with nested lists in brackets.
    fn outline(list: &Node) -> String {
        let Node::List(list) = list else { panic!() };
        let items: Vec<String> = list
            .children
            .iter()
            .map(|item| {
                let title = plain_text(item.children()[0].children());
                match item.children().get(1) {
                    Some(nested) => format!("{title}[{}]", outline(nested)),
                    None => title,
                }
            })
            .collect();
        items.join(" ")
    }

    async fn run(depth: u64, children: Vec<Node>) -> Document {
        run_with(json!({ "depth": depth, "inline": true }), children).await
    }

    async fn run_with(settings: Value, children: Vec<Node>) -> Document {
        let mut doc = Document::new("a.md");
        doc.children = children;
        let setup = lsdocs_plugin_sdk::Setup::with_settings(InitializeParams::default(), settings);
        let mut out = testing::run_hooks_in(&plugin(), &testing::context(&setup), vec![doc])
            .await
            .unwrap();
        out.remove(0).0
    }

    #[tokio::test]
    async fn lists_the_section_tree_after_the_title() {
        let doc = run(
            3,
            vec![
                section(
                    1,
                    "top",
                    vec![
                        section(2, "a", vec![section(3, "b", vec![section(4, "c", vec![])])]),
                        section(2, "d", vec![]),
                    ],
                ),
                section(1, "e", vec![]),
            ],
        )
        .await;
        let Node::Section(top) = &doc.children[0] else {
            panic!()
        };
        let Node::Custom(toc) = &top.children[1] else {
            panic!("{top:?}")
        };
        assert_eq!(toc.kind, "toc");
        assert_eq!(outline(&toc.children[0]), "A[B] D E");
    }

    #[tokio::test]
    async fn writes_toc_metadata() {
        let doc = run_with(
            json!({}),
            vec![section(2, "a", vec![section(3, "b", vec![])])],
        )
        .await;
        let toc = &doc.metadata["toc"];
        assert_eq!(toc[0]["title"], "A");
        assert_eq!(toc[0]["id"], "a");
        assert_eq!(toc[0]["level"], 2);
        assert_eq!(toc[0]["children"][0]["id"], "b");
        assert_eq!(toc[0]["children"][0]["level"], 3);
    }

    #[tokio::test]
    async fn toc_metadata_leaves_out_the_page_title() {
        let doc = run_with(
            json!({}),
            vec![section(1, "top", vec![section(2, "a", vec![])])],
        )
        .await;
        assert_eq!(doc.metadata["toc"][0]["id"], "a");
        assert_eq!(doc.metadata["toc"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn inline_list_only_when_asked() {
        let children = || vec![section(1, "top", vec![section(2, "a", vec![])])];
        let default = run_with(json!({}), children()).await;
        assert!(!default.descendants().any(|n| n.kind() == "custom:toc"));
        let asked = run_with(json!({ "inline": true }), children()).await;
        assert!(asked.descendants().any(|n| n.kind() == "custom:toc"));
    }

    #[tokio::test]
    async fn a_lone_title_gets_no_toc() {
        let doc = run(3, vec![section(1, "top", vec![section(4, "deep", vec![])])]).await;
        assert!(!doc.descendants().any(|n| n.kind() == "custom:toc"));
    }

    /// A custom node with this `toc` attribute.
    fn custom(toc: Value, children: Vec<Node>) -> Node {
        Node::Custom(Custom {
            kind: "api-item".into(),
            attrs: [("toc".to_owned(), toc)].into(),
            children,
            ..Custom::default()
        })
    }

    fn target(id: &str) -> Node {
        Node::ObjectTarget(ObjectTarget {
            id: id.into(),
            ..ObjectTarget::default()
        })
    }

    /// A marked node with only a title, its id in upper case.
    fn marked(id: &str, children: Vec<Node>) -> Node {
        let mut all = vec![target(id)];
        all.extend(children);
        custom(json!({ "title": id.to_uppercase() }), all)
    }

    /// Titles of `toc` metadata, with children in brackets.
    fn titles(entries: &Value) -> String {
        let titles: Vec<String> = entries
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                let title = entry["title"].as_str().unwrap();
                match titles(&entry["children"]) {
                    nested if nested.is_empty() => title.to_owned(),
                    nested => format!("{title}[{nested}]"),
                }
            })
            .collect();
        titles.join(" ")
    }

    /// A section holding a marked class, which holds a marked method and a
    /// section.
    fn page_with_a_class() -> Vec<Node> {
        let method = custom(
            json!({ "title": "run", "name": "pkg.C.run", "kind": "method" }),
            vec![Node::Anchor(Anchor {
                id: "py.C.run".into(),
                ..Anchor::default()
            })],
        );
        // What holds the members has no attribute of its own.
        let body = Node::Custom(Custom {
            kind: "api-body".into(),
            children: vec![method, section(3, "notes", vec![])],
            ..Custom::default()
        });
        let class = custom(
            json!({ "title": "C", "name": "pkg.C", "kind": "class" }),
            vec![target("py.C"), body],
        );
        vec![section(2, "api", vec![class])]
    }

    #[tokio::test]
    async fn marked_nodes_are_listed() {
        let doc = run_with(json!({}), page_with_a_class()).await;
        assert_eq!(
            doc.metadata["toc"],
            json!([{
                "id": "api",
                "title": "API",
                "level": 2,
                "children": [{
                    "id": "py.C",
                    "title": "C",
                    "name": "pkg.C",
                    "kind": "class",
                    "children": [
                        {
                            "id": "py.C.run",
                            "title": "run",
                            "name": "pkg.C.run",
                            "kind": "method",
                            "children": [],
                        },
                        { "id": "notes", "title": "NOTES", "level": 3, "children": [] },
                    ],
                }],
            }])
        );
    }

    #[tokio::test]
    async fn items_in_a_section_too_deep() {
        let doc = run_with(
            json!({ "depth": 2 }),
            vec![section(
                2,
                "a",
                vec![
                    marked("before", vec![]),
                    section(
                        3,
                        "deep",
                        vec![marked("item", vec![]), section(4, "deeper", vec![])],
                    ),
                    marked("after", vec![]),
                ],
            )],
        )
        .await;
        assert_eq!(titles(&doc.metadata["toc"]), "A[BEFORE ITEM AFTER]");
    }

    #[tokio::test]
    async fn items_in_other_nodes() {
        // The sections in a quote are not listed; the marked nodes are.
        let quote = Node::BlockQuote(BlockQuote {
            children: vec![
                section(3, "quoted", vec![marked("b", vec![marked("c", vec![])])]),
                marked("d", vec![]),
            ],
            ..BlockQuote::default()
        });
        let doc = run_with(
            json!({ "inline": true }),
            vec![section(
                1,
                "top",
                vec![section(2, "a", vec![quote]), section(2, "e", vec![])],
            )],
        )
        .await;
        assert_eq!(titles(&doc.metadata["toc"]), "A[B[C] D] E");
        let toc = doc
            .descendants()
            .find(|n| n.kind() == "custom:toc")
            .unwrap();
        assert_eq!(outline(&toc.children()[0]), "A E");
    }

    #[tokio::test]
    async fn a_marked_node_without_an_anchor() {
        let doc = run_with(
            json!({}),
            vec![section(
                2,
                "a",
                vec![custom(
                    json!({ "title": "Again" }),
                    vec![marked("b", vec![]), marked("c", vec![])],
                )],
            )],
        )
        .await;
        assert_eq!(titles(&doc.metadata["toc"]), "A[B C]");
    }

    #[tokio::test]
    async fn a_toc_attribute_that_is_none() {
        for toc in [json!(true), json!({}), json!({ "title": 3 })] {
            let doc = run_with(
                json!({}),
                vec![section(
                    2,
                    "a",
                    vec![custom(toc.clone(), vec![target("x"), marked("b", vec![])])],
                )],
            )
            .await;
            assert_eq!(titles(&doc.metadata["toc"]), "A[B]", "{toc}");
        }
    }

    #[tokio::test]
    async fn a_page_of_items_only() {
        // With `inline`, there is nothing to insert, nor a place for it.
        for inline in [false, true] {
            let doc = run_with(
                json!({ "inline": inline }),
                vec![marked("a", vec![marked("b", vec![])]), marked("c", vec![])],
            )
            .await;
            assert_eq!(titles(&doc.metadata["toc"]), "A[B] C");
            assert!(!doc.descendants().any(|n| n.kind() == "custom:toc"));
        }
    }

    #[tokio::test]
    async fn an_item_before_the_title() {
        let doc = run_with(
            json!({}),
            vec![
                marked("item", vec![]),
                section(1, "top", vec![section(2, "a", vec![])]),
            ],
        )
        .await;
        assert_eq!(titles(&doc.metadata["toc"]), "ITEM A");
    }

    #[tokio::test]
    async fn the_inline_list_has_no_items() {
        // Below a title: the inline list never holds the first section.
        let doc = run_with(
            json!({ "inline": true }),
            vec![section(1, "top", page_with_a_class())],
        )
        .await;
        let toc = doc
            .descendants()
            .find(|n| n.kind() == "custom:toc")
            .unwrap();
        assert_eq!(outline(&toc.children()[0]), "API[NOTES]");
        assert_eq!(titles(&doc.metadata["toc"]), "API[C[run NOTES]]");
    }
}
