mod corrected_file;
mod file_text;
mod otk0_command;
mod program_report;
mod source_directory;

use std::fs;
use std::path::Path;

use corrected_file::replace_the_only;
use file_text::text_of;
use otk0_command::{assert_output, run_in};
use program_report::assert_reported;
use source_directory::directory_with;

const REPORT: &str = "src/commands/report.otk";
const ITEM: &str = "src/stock/item.otk";
const REGISTER: &str = "src/stock/register.otk";

const REPORT_PROGRAM: &str = r#"import std.fs.FsError
import std.io
import stock.item
import stock.register

const TAB_WIDTH: i64 = 8

@spec(needs: { fs, io })
fn main() -> i64 {
    return match try register.read_items("stock.txt") {
        Ok(items) => {
            print_items(items)
            0
        },
        Err(error: item.StockError) => {
            io.eprintln(text_of(error))
            1
        },
        Err(_: FsError) => 2,
    }
}

@spec(needs: { io })
fn print_items(items: Vec<item.Item>) {
    for entry in items {
        let pieces = entry.count.raw()
        let state = if entry.is_sold_out() { "sold out" } else { "${pieces}" }
        io.println(columns(entry.name, second: state, width: 2 * TAB_WIDTH))
    }
}

fn columns(first: Str, second: Str, width: i64) -> Str {
    var line = first.clone()
    while line.len() < width {
        line.push_str(" ")
    }
    line.push_str(second)
    return line
}

fn text_of(error: item.StockError) -> Str {
    return match error {
        item.StockError.MissingCount(line) => "no count in `${line}`",
        item.StockError.WrongCount(line) => "a wrong count in `${line}`",
    }
}

test "columns are filled with spaces" {
    assert columns("tea", second: "12", width: 5) == "tea  12"
}
"#;

const ITEM_PROGRAM: &str = r#"/// How many pieces lie on the shelf.
pub type Count = i64 where self >= 0

pub struct Item {
    name: Str,
    count: Count,
}

pub enum StockError {
    MissingCount(Str),
    WrongCount(Str),
}

pub fn is_sold_out(self: Item) -> bool {
    return self.count.raw() == 0
}

pub fn take_all(mut self: Item) -> Count {
    let taken = self.count
    self.count = 0
    return taken
}
"#;

const REGISTER_PROGRAM: &str = r#"import std.fs
import std.fs.FsError
import stock.item.Count
import stock.item.Item
import stock.item.StockError

/// Reads one item from each line, such as `tea: 12`.
@spec(
    needs: { fs },
    fails: { FsError, StockError },
)
pub fn read_items(path: Str) -> Vec<Item> {
    var items = Vec<Item>.new()
    for line in fs.read_text(path)?.lines() {
        items.push(item_of(line)?)
    }
    return items
}

@spec(fails: { StockError })
fn item_of(line: Str) -> Item {
    let colon = match line.find(":") {
        Some(place) => place,
        None => fail StockError.MissingCount(line.clone()),
    }
    let digits = line.slice(colon + 1, line.len()).trim()
    let number = match digits.parse_i64() {
        Some(value) => value,
        None => fail StockError.WrongCount(line.clone()),
    }
    return match Count.check(number) {
        Some(count) => Item { name: line.slice(0, colon), count: count },
        None => fail StockError.WrongCount(line.clone()),
    }
}

test "an item is read from its line and taken from the shelf" {
    var tea = item_of("tea: 12")?
    assert tea.name == "tea"
    assert tea.take_all().raw() == 12
    assert tea.is_sold_out()
}
"#;

const PROGRAM: [(&str, &str); 3] = [
    (REPORT, REPORT_PROGRAM),
    (ITEM, ITEM_PROGRAM),
    (REGISTER, REGISTER_PROGRAM),
];

const MISSING_ARM: &str = concat!(
    r#"{"code":"E0218","kind":"non_exhaustive_match","severity":"error","#,
    r#""file":"src/commands/report.otk","line":10,"col":12,"#,
    r#""message":"this `match` has no arm for `Err(_: FsError)`"}"#,
    "\n",
);
const ARGUMENT_WITHOUT_ITS_NAME: &str = concat!(
    r#"{"code":"E0705","kind":"wrong_argument_name","severity":"error","#,
    r#""file":"src/commands/report.otk","line":27,"col":55,"#,
    r#""message":"this argument needs its name, `width: ...`, because `columns` has 3 parameters","#,
    r#""fix":{"line":27,"replace":"2 * TAB_WIDTH","with":"width: 2 * TAB_WIDTH"}}"#,
    "\n",
);
const UNUSED_IMPORT: &str = concat!(
    r#"{"code":"E0703","kind":"unused_name","severity":"error","#,
    r#""file":"src/stock/item.otk","line":1,"col":15,"#,
    r#""message":"the import `FsError` is never used","#,
    r#""fix":{"line":1,"delete":"import std.fs.FsError"}}"#,
    "\n",
);
const UNKNOWN_NAME: &str = concat!(
    r#"{"code":"E0205","kind":"unknown_name","severity":"error","#,
    r#""file":"src/stock/register.otk","line":17,"col":12,"#,
    r#""message":"there is no name `rows` here"}"#,
    "\n",
);
const WRONG_TYPE: &str = concat!(
    r#"{"code":"E0209","kind":"type_mismatch","severity":"error","#,
    r#""file":"src/stock/register.otk","line":32,"col":66,"#,
    r#""message":"expected `Count`, found `i64`"}"#,
    "\n",
);
const SORTED_DIAGNOSTICS: [&str; 5] = [
    MISSING_ARM,
    ARGUMENT_WITHOUT_ITS_NAME,
    UNUSED_IMPORT,
    UNKNOWN_NAME,
    WRONG_TYPE,
];

const FIX_THEN_FOUR_CORRECTIONS: [(&str, &str, &str, &str); 5] = [
    (
        ARGUMENT_WITHOUT_ITS_NAME,
        REPORT,
        "2 * TAB_WIDTH",
        "width: 2 * TAB_WIDTH",
    ),
    (
        MISSING_ARM,
        REPORT,
        "            1\n        },\n",
        "            1\n        },\n        Err(_: FsError) => 2,\n",
    ),
    (
        UNUSED_IMPORT,
        ITEM,
        "import std.fs.FsError\n\n/// How many",
        "/// How many",
    ),
    (UNKNOWN_NAME, REGISTER, "return rows", "return items"),
    (WRONG_TYPE, REGISTER, "count: number", "count: count"),
];

const TYPE_THAT_NO_OTHER_BRANCH_SHARES: &str = concat!(
    r#"{"code":"E0209","kind":"type_mismatch","severity":"error","#,
    r#""file":"src/commands/report.otk","line":27,"col":81,"#,
    r#""message":"expected `Str`, found `i64`; the type comes from the value at 27:46"}"#,
    "\n",
);
const WRONG_OPERAND: &str = concat!(
    r#"{"code":"E0209","kind":"type_mismatch","severity":"error","#,
    r#""file":"src/commands/report.otk","line":28,"col":63,"#,
    r#""message":"expected `bool`, found `i64`"}"#,
    "\n",
);
const UNKNOWN_TYPE_OF_SELF: &str = concat!(
    r#"{"code":"E0206","kind":"unknown_type","severity":"error","#,
    r#""file":"src/stock/item.otk","line":18,"col":27,"#,
    r#""message":"there is no type `Items`"}"#,
    "\n",
);
const MISSING_ARM_THAT_GIVES_THE_TYPE: &str = concat!(
    r#"{"code":"E0218","kind":"non_exhaustive_match","severity":"error","#,
    r#""file":"src/stock/register.otk","line":22,"col":17,"#,
    r#""message":"this `match` has no arm for `Some`"}"#,
    "\n",
);
const ONE_DIAGNOSTIC_FOR_EACH_CAUSE: [&str; 4] = [
    TYPE_THAT_NO_OTHER_BRANCH_SHARES,
    WRONG_OPERAND,
    UNKNOWN_TYPE_OF_SELF,
    MISSING_ARM_THAT_GIVES_THE_TYPE,
];

const CORRECTIONS_OF_THE_CAUSES: [(&str, &str, &str, &str); 4] = [
    (
        UNKNOWN_TYPE_OF_SELF,
        ITEM,
        "mut self: Items",
        "mut self: Item",
    ),
    (
        WRONG_OPERAND,
        REPORT,
        "width: !TAB_WIDTH",
        "width: 2 * TAB_WIDTH",
    ),
    (
        MISSING_ARM_THAT_GIVES_THE_TYPE,
        REGISTER,
        concat!(
            "let found = match line.find(\":\") {\n        None => None,\n    }\n",
            "    let colon = match found {",
        ),
        "let colon = match line.find(\":\") {",
    ),
    (
        TYPE_THAT_NO_OTHER_BRANCH_SHARES,
        REPORT,
        "else if pieces > 99 { 99 } else { pieces }",
        "else { \"${pieces}\" }",
    ),
];

const MODULES_MISSING_WITHOUT_THE_ROOT: &str = concat!(
    "src/commands/report.otk:3:8: error[E0201] unknown_module: ",
    "there is no module `stock.item`: no file `src/commands/stock/item.otk`\n",
    "src/commands/report.otk:4:8: error[E0201] unknown_module: ",
    "there is no module `stock.register`: no file `src/commands/stock/register.otk`\n",
);

#[track_caller]
fn assert_each_correction_takes_its_diagnostic(
    directory: &Path,
    sorted_diagnostics: &[&str],
    corrections: &[(&str, &str, &str, &str)],
) {
    for (_, file, wrong, right) in corrections {
        replace_the_only(directory, file, right, wrong);
    }
    let mut remaining = sorted_diagnostics.to_vec();
    for (diagnostic, file, wrong, right) in corrections {
        assert_reported(directory, REPORT, &remaining);
        replace_the_only(directory, file, wrong, right);
        remaining.retain(|line| line != diagnostic);
    }
    assert_reported(directory, REPORT, &[]);
}

#[test]
fn four_causes_over_three_modules_give_four_diagnostics() {
    let directory = directory_with("wire_one_diagnostic_for_each_cause", &PROGRAM);
    assert_each_correction_takes_its_diagnostic(
        &directory,
        &ONE_DIAGNOSTIC_FOR_EACH_CAUSE,
        &CORRECTIONS_OF_THE_CAUSES,
    );
}

#[test]
fn a_program_of_three_modules_goes_from_five_errors_to_a_clean_check() {
    let directory = directory_with("wire_names_and_types", &PROGRAM);
    assert_each_correction_takes_its_diagnostic(
        &directory,
        &SORTED_DIAGNOSTICS,
        &FIX_THEN_FOUR_CORRECTIONS,
    );

    assert_output(
        &run_in(&directory, &["check", REPORT]),
        1,
        "",
        MODULES_MISSING_WITHOUT_THE_ROOT,
    );

    for (file, canonical_text) in PROGRAM {
        let wrong_layout = canonical_text.replace("    ", " ");
        fs::write(directory.join(file), wrong_layout).expect("the file is writable");
    }
    assert_reported(&directory, REPORT, &[]);
    assert_output(&run_in(&directory, &["fmt", "src"]), 0, "", "");
    for (file, canonical_text) in PROGRAM {
        assert_eq!(text_of(&directory, file), canonical_text);
    }
    assert_reported(&directory, REPORT, &[]);
}
