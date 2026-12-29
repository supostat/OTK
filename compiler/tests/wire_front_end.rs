mod file_text;
mod otk0_command;
mod source_directory;

use std::fs;
use std::path::Path;

use file_text::text_of;
use otk0_command::{assert_output, run_in};
use source_directory::directory_with;

const PROGRAM: &str = "sources/nested/account.otk";
const BROKEN: &str = "sources/broken.otk";

const PROGRAM_IN_A_WRONG_LAYOUT: &str = r#"// Withdrawals from an account.


import std.fs
import   std.fs.FsError
/// The largest withdrawal.
const LIMIT:i64=100
enum AccountError { NotEnough( i64 ), OverLimit }

struct Account {
  owner : Str,
    balance:i64
}
// ---------- Withdrawals ----------

@spec( needs:{fs}, fails:{AccountError,FsError}, requires:{amount>0} )
pub fn withdraw( mut account:Account, amount:i64 )->i64 {
  if amount>LIMIT { fail AccountError.OverLimit }

  if amount>account.balance {
  // Nothing was taken yet.
      fail AccountError.NotEnough( account.balance )
  }
  account.balance=account.balance-amount    // never below zero
  fs
    .append_text(
      "withdrawals.log",
      "${account.owner}\n",
    )?
  return account.balance }
fn state_of(account:Account)->Str {
  return match account.balance { 0=>"empty", _=>if account.balance<LIMIT {
      "low"
    } else {
      "good"
    } }
}
test "an account without money is empty"   {
    let account = Account{owner:"Ann",balance:0}
    assert state_of( account )=="empty"
}"#;

const CANONICAL_PROGRAM: &str = r#"// Withdrawals from an account.

import std.fs
import std.fs.FsError

/// The largest withdrawal.
const LIMIT: i64 = 100

enum AccountError {
    NotEnough(i64),
    OverLimit,
}

struct Account {
    owner: Str,
    balance: i64,
}

// ---------- Withdrawals ----------

@spec(
    needs: { fs },
    fails: { AccountError, FsError },
    requires: { amount > 0 },
)
pub fn withdraw(mut account: Account, amount: i64) -> i64 {
    if amount > LIMIT {
        fail AccountError.OverLimit
    }
    if amount > account.balance {
        // Nothing was taken yet.
        fail AccountError.NotEnough(account.balance)
    }
    account.balance = account.balance - amount // never below zero
    fs.append_text("withdrawals.log", "${account.owner}\n")?
    return account.balance
}

fn state_of(account: Account) -> Str {
    return match account.balance {
        0 => "empty",
        _ => if account.balance < LIMIT { "low" } else { "good" },
    }
}

test "an account without money is empty" {
    let account = Account { owner: "Ann", balance: 0 }
    assert state_of(account) == "empty"
}
"#;

const PROGRAM_WITH_A_SYNTAX_ERROR: &str = "fn  total( a:i64 )->i64 {\n  let = a\n}";

const SYNTAX_ERROR_AS_JSON: &str = concat!(
    r#"{"code":"E0101","kind":"unexpected_token","severity":"error","#,
    r#""file":"sources/broken.otk","line":2,"col":7,"#,
    r#""message":"expected a variable name or `_`, found `=`"}"#,
    "\n",
);

const SYNTAX_ERROR_AS_TEXT: &str = concat!(
    "sources/broken.otk:2:7: error[E0101] unexpected_token: ",
    "expected a variable name or `_`, found `=`\n",
);

const READINGS: &str = "sources/nested/readings.otk";
const BRACE_ON_THE_NEXT_LINE: &str = "sources/brace_on_the_next_line.otk";
const DOCUMENTATION_AFTER_CODE: &str = "sources/documentation_after_code.otk";
const NESTING_PAST_THE_BOUND: &str = "sources/nesting_past_the_bound.otk";

const READINGS_IN_A_WRONG_LAYOUT: &str = r#"//////////////// Readings ////////////////
/// What one station measured.
struct Reading {
  /// The name in the register.
  station:Str, // never empty

      /// In degrees, below the freezing point as well.
  degrees:i64 }
enum Weather { // from cold to warm
    /// The degrees below the freezing point.
  Frost( i64 ),
  /// Everything else.
    Mild }

//////////////// Questions ////////////////

pub fn weather_of( reading:Reading )->Weather {
  return match reading.degrees { - 1|0=>Weather.Frost( 0 ),
    -40 => Weather.Frost( - 40 ), // the scale ends here
    _=>Weather.Mild }
}
pub fn readings_between(readings: Vec<Reading>, lowest_degrees: i64, highest_degrees: i64) -> Vec<Reading> {
  var found=Vec<Reading>.new()
  for reading in readings {

    if reading.degrees>=lowest_degrees&&reading.degrees<=highest_degrees { found.push( reading ) }
  }
  return found }
test "only cold stations are found" {
  let readings=[ // from north to south
    Reading{station:"Inari",degrees:-12}, Reading { station: "Turku",
      degrees: 3 } // on the coast
  ]
  let found = readings_between( readings, lowest_degrees:-40, // the end of the scale
    highest_degrees : 0 )
  assert found.len( )==1
}"#;

const CANONICAL_READINGS: &str = r#"//////////////// Readings ////////////////
/// What one station measured.
struct Reading {
    /// The name in the register.
    station: Str, // never empty
    /// In degrees, below the freezing point as well.
    degrees: i64,
}

enum Weather { // from cold to warm
    /// The degrees below the freezing point.
    Frost(i64),
    /// Everything else.
    Mild,
}

//////////////// Questions ////////////////

pub fn weather_of(reading: Reading) -> Weather {
    return match reading.degrees {
        -1 | 0 => Weather.Frost(0),
        -40 => Weather.Frost(-40), // the scale ends here
        _ => Weather.Mild,
    }
}

pub fn readings_between(
    readings: Vec<Reading>,
    lowest_degrees: i64,
    highest_degrees: i64,
) -> Vec<Reading> {
    var found = Vec<Reading>.new()
    for reading in readings {
        if reading.degrees >= lowest_degrees && reading.degrees <= highest_degrees {
            found.push(reading)
        }
    }
    return found
}

test "only cold stations are found" {
    let readings = [
        // from north to south
        Reading { station: "Inari", degrees: -12 },
        Reading { station: "Turku", degrees: 3 }, // on the coast
    ]
    let found = readings_between(
        readings,
        lowest_degrees: -40, // the end of the scale
        highest_degrees: 0,
    )
    assert found.len() == 1
}
"#;

const FUNCTION_WITH_ITS_BRACE_ON_THE_NEXT_LINE: &str =
    "fn station_names() -> Vec<Str>\n{\n    return []\n}\n";

const STRUCT_WITH_DOCUMENTATION_AFTER_CODE: &str =
    "struct Station {\n    name: Str, /// Never empty.\n}\n";

const ERRORS_OF_THREE_FILES_AS_JSON: &str = concat!(
    r#"{"code":"E0101","kind":"unexpected_token","severity":"error","#,
    r#""file":"sources/brace_on_the_next_line.otk","line":1,"col":31,"#,
    r#""message":"expected `{`, found the end of the line"}"#,
    "\n",
    r#"{"code":"E0110","kind":"misplaced_documentation","severity":"error","#,
    r#""file":"sources/documentation_after_code.otk","line":2,"col":16,"#,
    r#""message":"misplaced documentation comment: "#,
    r#"it stands on its own line before a declaration, a struct field or an enum variant","#,
    r#""fix":{"line":2,"replace":"///","with":"//"}}"#,
    "\n",
    r#"{"code":"E0111","kind":"nesting_too_deep","severity":"error","#,
    r#""file":"sources/nesting_past_the_bound.otk","line":1,"col":148,"#,
    r#""message":"an expression goes past the bound of 128 nested levels"}"#,
    "\n",
);

fn assert_becomes_canonical(
    directory: &Path,
    program: &str,
    line_of_first_difference: usize,
    canonical_text: &str,
) {
    let run = |arguments: &[&str]| run_in(directory, arguments);
    let original_text = text_of(directory, program);
    let tree = run(&["parse", program]).stdout;
    let tree = String::from_utf8(tree).expect("a tree in UTF-8");

    assert_output(&run(&["check", "sources"]), 0, "", "");
    let first_difference = format!("{program}:{line_of_first_difference}\n");
    assert_output(
        &run(&["fmt", "sources", "--check"]),
        1,
        &first_difference,
        "",
    );
    assert_eq!(text_of(directory, program), original_text);
    assert_output(&run(&["fmt", "sources"]), 0, "", "");
    assert_eq!(text_of(directory, program), canonical_text);
    assert_output(&run(&["fmt", "sources", "--check"]), 0, "", "");
    assert_output(&run(&["parse", program]), 0, &tree, "");
}

#[test]
fn a_program_becomes_canonical_and_a_broken_file_beside_it_is_left_alone() {
    let directory = directory_with("wire_front_end", &[(PROGRAM, PROGRAM_IN_A_WRONG_LAYOUT)]);
    let run = |arguments: &[&str]| run_in(&directory, arguments);
    assert_becomes_canonical(&directory, PROGRAM, 3, CANONICAL_PROGRAM);

    for (file, text) in [
        (PROGRAM, PROGRAM_IN_A_WRONG_LAYOUT),
        (BROKEN, PROGRAM_WITH_A_SYNTAX_ERROR),
    ] {
        fs::write(directory.join(file), text).expect("the file is writable");
    }
    assert_output(
        &run(&["check", "sources", "--json"]),
        1,
        SYNTAX_ERROR_AS_JSON,
        "",
    );
    assert_output(&run(&["fmt", "sources"]), 1, "", SYNTAX_ERROR_AS_TEXT);
    assert_eq!(text_of(&directory, PROGRAM), CANONICAL_PROGRAM);
    assert_eq!(text_of(&directory, BROKEN), PROGRAM_WITH_A_SYNTAX_ERROR);
}

#[test]
fn a_program_with_the_reviewed_forms_becomes_canonical_and_each_broken_file_gives_one_error() {
    let directory = directory_with(
        "wire_reviewed_front_end",
        &[(READINGS, READINGS_IN_A_WRONG_LAYOUT)],
    );
    let run = |arguments: &[&str]| run_in(&directory, arguments);
    assert_becomes_canonical(&directory, READINGS, 4, CANONICAL_READINGS);

    let too_deep = format!(
        "const DEPTH: i64 = {}1{}\n",
        "(".repeat(128),
        ")".repeat(128)
    );
    for (file, text) in [
        (
            BRACE_ON_THE_NEXT_LINE,
            FUNCTION_WITH_ITS_BRACE_ON_THE_NEXT_LINE,
        ),
        (
            DOCUMENTATION_AFTER_CODE,
            STRUCT_WITH_DOCUMENTATION_AFTER_CODE,
        ),
        (NESTING_PAST_THE_BOUND, &too_deep),
    ] {
        fs::write(directory.join(file), text).expect("the file is writable");
    }
    assert_output(
        &run(&["check", "sources", "--json"]),
        1,
        ERRORS_OF_THREE_FILES_AS_JSON,
        "",
    );

    let fixed_file = directory.join(DOCUMENTATION_AFTER_CODE);
    let fixed_text = STRUCT_WITH_DOCUMENTATION_AFTER_CODE.replace("///", "//");
    fs::write(fixed_file, fixed_text).expect("the file is writable");
    assert_output(&run(&["check", DOCUMENTATION_AFTER_CODE]), 0, "", "");
}
