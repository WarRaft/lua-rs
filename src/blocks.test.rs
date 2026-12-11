use super::*;

#[test]
fn blocks_by_their_words() {
    let src = "function f()\n    for i = 1, 2 do\n        if a then\n        elseif b then\n        end\n    end\n    repeat\n    until x\nend\n";
    let got: Vec<_> = blocks(src).iter().map(|b| (b.opener, b.line, b.parts.clone(), b.end)).collect();
    assert_eq!(got, [("function", 1, vec![], Some(9)), ("for", 2, vec![], Some(6)), ("if", 3, vec![4], Some(5)), ("repeat", 7, vec![], Some(8))]);
}

#[test]
fn what_enter_closes() {
    let close = |src: &str, line: usize| close_after(&blocks(src), src.lines().nth(line - 1).unwrap_or(""), line);
    assert_eq!(close("function f()\n", 1), Some(Close { closer: Some("end"), insert: None }));
    assert_eq!(close("function f()\n    if a\n    \nend\n", 2), Some(Close { closer: Some("end"), insert: Some((9, " then")) }));
    assert_eq!(close("function f()\n    while x\n    \nend\n", 2), Some(Close { closer: Some("end"), insert: Some((12, " do")) }));
    assert_eq!(close("repeat\n", 1).and_then(|c| c.closer), Some("until"));
    assert_eq!(close("local g = function()\n", 1).and_then(|c| c.closer), Some("end"));
    assert_eq!(close("function f()\nend\n", 1), None);
}
