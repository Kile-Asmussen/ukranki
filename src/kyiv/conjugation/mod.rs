use html5ever::tree_builder::TreeSink;
use scraper::{Html, HtmlTreeSink, Selector};

use crate::kyiv::glossary::{EMPTY_CELL_PLACEHOLDER, translate_term};

#[cfg(test)]
#[path = "test.rs"]
mod test;

/// Cleans up a Kyiv Dictionary conjugation/declension page fragment: drops
/// rows whose only data cells are the `--------` empty-form placeholder, and
/// translates grammar terms (case names, mood/tense headers, etc.) that
/// appear as a `<th>` cell's entire text content via the glossary.
pub fn clean_conjugation_table(html: &str) -> String {
    let document = Html::parse_fragment(html);

    let row_selector = Selector::parse("tr").unwrap();
    let cell_selector = Selector::parse("td").unwrap();

    let empty_row_ids: Vec<_> = document
        .select(&row_selector)
        .filter(|row| {
            let cells: Vec<_> = row.select(&cell_selector).collect();
            !cells.is_empty()
                && cells
                    .iter()
                    .all(|cell| cell.text().collect::<String>().trim() == EMPTY_CELL_PLACEHOLDER)
        })
        .map(|row| row.id())
        .collect();

    let tree = HtmlTreeSink::new(document);
    for id in empty_row_ids {
        tree.remove_from_parent(&id);
    }
    let document = tree.finish();

    let html = document.root_element().inner_html();
    translate_terms(&html)
}

/// Replaces every exact occurrence of a known Kyiv Dictionary grammar term
/// (as a `<th>...</th>` cell's full text content) with its English
/// translation. Relies on these terms being distinctive strings that never
/// coincide with actual Ukrainian word-form data.
fn translate_terms(html: &str) -> String {
    let th_selector = Selector::parse("th").unwrap();
    let document = Html::parse_fragment(html);

    let mut result = html.to_string();
    for th in document.select(&th_selector) {
        let text = th.text().collect::<String>();
        let trimmed = text.trim();
        if let Some(english) = translate_term(trimmed) {
            let needle = format!(">{trimmed}<");
            let replacement = format!(">{english}<");
            result = result.replacen(&needle, &replacement, 1);
        }
    }
    result
}
