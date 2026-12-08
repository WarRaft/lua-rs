use super::*;

fn fixed(src: &str, line: usize) -> Vec<(&'static str, String)> {
    actions(src, line, line).into_iter().map(|a| (a.name, parser_rs::apply_edits(src, &a.edits))).collect()
}

#[test]
fn an_empty_else_goes() {
    let src = "if x then f() else end\nif y then\n  f()\nelse\nend\n";
    assert_eq!(fixed(src, 1), vec![("empty-else", src.replacen(" else end", " end", 1))]);
    assert_eq!(fixed(src, 4), vec![("empty-else", src.replace("  f()\nelse\nend", "  f()\nend"))]);
    assert!(fixed("if x then f() else -- later\nend\n", 1).is_empty());
}

#[test]
fn an_unused_local_goes_with_its_line_when_making_it_does_nothing() {
    let src = "local function f()\n  local a = 1\n  local b = g()\n  local c = -2\n  local d = t.x\nend\nf()\n";
    assert_eq!(fixed(src, 2), vec![("unused-local", src.replace("  local a = 1\n", ""))]);
    assert!(fixed(src, 3).is_empty());
    assert_eq!(fixed(src, 4), vec![("unused-local", src.replace("  local c = -2\n", ""))]);
    // `t.x` may call a metamethod.
    assert!(fixed(src, 5).is_empty());
}
