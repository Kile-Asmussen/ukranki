use html5ever::tree_builder::TreeSink;
use scraper::{Html, HtmlTreeSink, Selector};

#[cfg(test)]
#[path = "test.rs"]
mod test;

/// Strips Kyiv Dictionary "line noise" from a `results-panel-list` HTML
/// fragment: transitive/intransitive markers, register/dialect/domain
/// labels, and info-icon tooltip cruft. None of these are meant for a reader
/// already fluent in English (per SPEC.md's rationale for discarding
/// possible-translation markers).
pub fn strip_definition_noise(html: &str) -> String {
    let noise_selectors = [
        // Transitive/intransitive markers (verb-specific).
        Selector::parse(r#"span[style="color: violet"]"#).unwrap(),
        // Register/dialect/domain labels attached to individual translation words.
        Selector::parse(".translation-specification-after").unwrap(),
        // Info-icon tooltip cruft (paired with its always-empty sibling container).
        Selector::parse(".word-info-icon-container").unwrap(),
        Selector::parse(".word-info-container").unwrap(),
    ];

    let document = Html::parse_fragment(html);
    let node_ids: Vec<_> = noise_selectors
        .iter()
        .flat_map(|selector| document.select(selector))
        .map(|el| el.id())
        .collect();

    let tree = HtmlTreeSink::new(document);
    for id in node_ids {
        tree.remove_from_parent(&id);
    }
    let document = tree.finish();
    document.root_element().inner_html()
}
