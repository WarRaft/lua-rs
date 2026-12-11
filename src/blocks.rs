//! Lua's blocks by its tokens ([`parser_rs::blocks`]): `function`, `if`
//! (`elseif`, `else` its parts), `do`, `while` and `for` (from their word
//! to the `do` that opens their body) to `end`; `repeat` to `until`. The
//! one model of the editor's folds, declarations' ends and what a line
//! break closes.

use parser_rs::blocks::{Block, Builder, Close};
use parser_rs::{tokenize_lossy, Kw, TokenKind};

/// The blocks of `src`, in the order they open
/// ([`parser_rs::blocks::Builder`]).
pub fn blocks(src: &str) -> Vec<Block> {
    let lexed = tokenize_lossy(src, &crate::lexer::SPEC);
    let past = lexed.tokens.iter().map(|t| t.end_line).max().unwrap_or(0) + 1;
    let mut b = Builder::new();
    // A `while` or `for` whose `do` is still to come: its word and place.
    let mut header: Option<(&'static str, (usize, usize))> = None;
    for t in &lexed.tokens {
        let TokenKind::Keyword(kw) = t.kind else { continue };
        let at = (t.line, t.col);
        match kw {
            Kw::Function => b.open("function", "end", at, at),
            Kw::If => b.open("if", "end", at, at),
            Kw::Repeat => b.open("repeat", "until", at, at),
            Kw::While => header = Some(("while", at)),
            Kw::For => header = Some(("for", at)),
            // A `while`'s, `for`'s `do` opens their block, from their word.
            Kw::Do => {
                let (opener, from) = header.take().unwrap_or(("do", at));
                b.open(opener, "end", from, from);
            }
            Kw::ElseIf | Kw::Else => b.part("if", t.line),
            Kw::End => {
                b.close("end", at);
            }
            Kw::Until => {
                b.close("until", at);
            }
            _ => {}
        }
    }
    b.finish(past)
}

/// What a line broken after line `line` of `src` closes
/// ([`parser_rs::blocks::to_close`]): its left-open block's `end` (a
/// `repeat`'s `until`), and the `then` an `if` / `elseif` lacks, the `do`
/// a `while` / `for` lacks, after the line's last token.
///
/// `blocks` are the file's ([`blocks`], worked out once a version), `text`
/// is line `line`'s own: only it is lexed.
pub fn close_after(blocks: &[Block], text: &str, line: usize) -> Option<Close> {
    let closer = parser_rs::blocks::to_close(blocks, line).map(|b| b.closer);
    let lexed = parser_rs::lexer::tokenize_lossy_at(text, &crate::lexer::SPEC, line);
    let here = parser_rs::blocks::line_tokens(&lexed.tokens, line);
    let insert = parser_rs::blocks::lacking(&here, &[Kw::If, Kw::ElseIf], Kw::Then, " then")
        .or_else(|| parser_rs::blocks::lacking(&here, &[Kw::While, Kw::For], Kw::Do, " do"));
    // `while x` with no `do`: its block isn't open yet, but will be.
    let closer = closer.or_else(|| matches!(insert, Some((_, " do"))).then_some("end"));
    (closer.is_some() || insert.is_some()).then_some(Close { closer, insert })
}

#[cfg(test)]
#[path = "blocks.test.rs"]
mod tests;
