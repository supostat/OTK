mod otk0_command;
mod source_directory;

use std::fs;

use otk0_command::{assert_output, run_in};
use source_directory::{directory_with, text_of};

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

#[test]
fn a_program_becomes_canonical_and_a_broken_file_beside_it_is_left_alone() {
    let directory = directory_with("wire_front_end", &[(PROGRAM, PROGRAM_IN_A_WRONG_LAYOUT)]);
    let run = |arguments: &[&str]| run_in(&directory, arguments);
    let tree = run(&["parse", PROGRAM]).stdout;
    let tree = String::from_utf8(tree).expect("a tree in UTF-8");

    assert_output(&run(&["check", "sources"]), 0, "", "");
    let first_difference = format!("{PROGRAM}:3\n");
    assert_output(
        &run(&["fmt", "sources", "--check"]),
        1,
        &first_difference,
        "",
    );
    assert_eq!(text_of(&directory, PROGRAM), PROGRAM_IN_A_WRONG_LAYOUT);
    assert_output(&run(&["fmt", "sources"]), 0, "", "");
    assert_eq!(text_of(&directory, PROGRAM), CANONICAL_PROGRAM);
    assert_output(&run(&["fmt", "sources", "--check"]), 0, "", "");
    assert_output(&run(&["parse", PROGRAM]), 0, &tree, "");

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
