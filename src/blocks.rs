//! Lua's blocks by its tokens ([`parser_rs::blocks`]): `function`, `if`
//! (`elseif`, `else` its parts), `do`, `while` and `for` (from their word
//! to the `do` that opens their body) to `end`; `repeat` to `until`. The
//! one model of the editor's folds, declarations' ends and what a line
//! break closes.

use parser_rs::blocks::{Block, Close};
use parser_rs::{tokenize_lossy, Kw, TokenKind};

/// The blocks of `src`, in the order they open.
pub fn blocks(src: &str) -> Vec<Block> {
    let lexed = tokenize_lossy(src, &crate::lexer::SPEC);
    let past = lexed.tokens.iter().map(|t| t.end_line).max().unwrap_or(0) + 1;
    let mut out: Vec<Block> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    // A `while` or `for` whose `do` is still to come.
    let mut header: Option<(&'static str, usize, usize)> = None;
    for t in &lexed.tokens {
        let TokenKind::Keyword(kw) = t.kind else { continue };
        let at = (t.line, t.col);
        let open = match kw {
            Kw::Function => Some(("function", at)),
            Kw::If => Some(("if", at)),
            Kw::Repeat => Some(("repeat", at)),
            Kw::While | Kw::For => {
                header = Some((if kw == Kw::While { "while" } else { "for" }, t.line, t.col));
                None
            }
            Kw::Do => Some(header.take().map_or(("do", at), |(w, l, c)| (w, (l, c)))),
            Kw::ElseIf | Kw::Else => {
                if let Some(&top) = stack.last().filter(|&&b| out[b].opener == "if") {
                    out[top].parts.push(t.line);
                }
                None
            }
            Kw::End | Kw::Until => {
                let want = |o: &str| (o == "repeat") == (kw == Kw::Until);
                if let Some(k) = stack.iter().rposition(|&b| want(out[b].opener)) {
                    for &b in &stack[k..] {
                        out[b].until = t.line;
                        out[b].stop = (t.line, t.col);
                    }
                    out[stack[k]].end = Some(t.line);
                    stack.truncate(k);
                }
                None
            }
            _ => None,
        };
        if let Some((opener, (line, col))) = open {
            let closer = if opener == "repeat" { "until" } else { "end" };
            stack.push(out.len());
            out.push(Block { opener, closer, line, col, head: (line, col), parts: Vec::new(), end: None, until: past, stop: (past, 0) });
        }
    }
    out
}

/// What a line broken after line `line` of `src` closes
/// ([`parser_rs::blocks::to_close`]): its left-open block's `end` (a
/// `repeat`'s `until`), and the `then` an `if` / `elseif` lacks, the `do`
/// a `while` / `for` lacks, after the line's last token.
pub fn close_after(src: &str, line: usize) -> Option<Close> {
    let all = blocks(src);
    let closer = parser_rs::blocks::to_close(&all, line).map(|b| b.closer);
    let lexed = tokenize_lossy(src, &crate::lexer::SPEC);
    let here: Vec<_> = lexed.tokens.iter().filter(|t| t.line == line && t.kind != TokenKind::Eof).collect();
    let has = |k: Kw| here.iter().any(|t| t.kind == TokenKind::Keyword(k));
    let lacks = match here.first().map(|t| &t.kind) {
        Some(TokenKind::Keyword(Kw::If | Kw::ElseIf)) if !has(Kw::Then) => Some(" then"),
        Some(TokenKind::Keyword(Kw::While | Kw::For)) if !has(Kw::Do) => Some(" do"),
        _ => None,
    };
    let insert = lacks.filter(|_| here.len() > 1).and_then(|w| here.last().map(|t| (t.end_col, w)));
    // `while x` with no `do`: its block isn't open yet, but will be.
    let closer = closer.or_else(|| matches!(insert, Some((_, " do"))).then_some("end"));
    (closer.is_some() || insert.is_some()).then_some(Close { closer, insert })
}

#[cfg(test)]
#[path = "blocks.test.rs"]
mod tests;
