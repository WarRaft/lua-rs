//! Quick fixes (the editor's light bulb): `parser_rs::quickfix`'s, an
//! empty `else`, an unused local
//! removed, each proved by this crate's tree.

use parser_rs::quickfix::{self, Action, Found, Language};

/// The fixes changing lines `from..=to` (from 1) of `src`; none when it
/// doesn't parse.
pub fn actions(src: &str, from: usize, to: usize) -> Vec<Action> {
    let Ok(program) = crate::parse(src) else { return Vec::new() };
    let mut found = Found::default();
    for d in crate::lint::lint(&program) {
        if d.rule == parser_rs::rule::UNUSED_LOCAL
            && let Some(name) = d.message.split('\'').nth(1)
        {
            found.unused.push((d.line, name.to_string()));
        }
    }
    let tree = |text: &str| crate::parse(text).ok().map(|p| crate::printer::build_tree(&p));
    let lang = Language { spec: &crate::lexer::SPEC, tree: &tree, braces: false, value_types: None };
    quickfix::actions(src, &lang, &found, from, to)
}

#[cfg(test)]
#[path = "fix.test.rs"]
mod tests;
