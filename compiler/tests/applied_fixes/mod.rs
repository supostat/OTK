use std::cmp::Reverse;

use otk0::fix::Fix;

#[track_caller]
pub fn with_fixes_applied(text: &str, fixes: &[Fix]) -> String {
    let mut lines = Vec::new();
    for line in text.lines() {
        lines.push(String::from(line));
    }
    let mut from_the_last_line = fixes.to_vec();
    from_the_last_line.sort_by_key(|fix| Reverse(fix.line()));
    for fix in from_the_last_line {
        match fix {
            Fix::Insert { line, insert } => lines.insert(line - 1, insert),
            Fix::Delete { line, delete } => assert_eq!(lines.remove(line - 1), delete),
            Fix::Replace {
                line,
                replace,
                with,
            } => {
                let changed = &mut lines[line - 1];
                assert_eq!(changed.matches(&replace).count(), 1, "{changed}: {replace}");
                *changed = changed.replace(&replace, &with);
            }
        }
    }
    lines.join("\n") + "\n"
}
