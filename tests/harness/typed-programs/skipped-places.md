# Places where the generator plants no error

The generator writes right programs and plants one error in each. In some places it holds an error back although the
construct is in the program. This list names these places, what `otk0 check` answers there, and what pins the answer.

It has two parts. Each entry of the first part is a condition that holds an error back: under its other branch the
generator offers the error for the same construct. An entry quotes the condition as it stands in the file. When a
condition changes, its entry changes with it. The second part, at the end, names the constructs that no branch offers an
error for.

These conditions have no entry:

- The condition only says that the construct is not in the program, or it chooses which construct is written.
- The program would stay right with the change, as with `?` on a fallible call in a test.
- The guard has never held an error back: `first < first_piece[line_count]` in `offer_change` of `planted-errors.awk`,
  and `level < POSTFIX_LEVEL` in `put_literal` of `values.awk`. No program of 1500 on seeds 1 to 5 met them.

`a question for the owner` means that the answer breaks the rule "one cause produces one diagnostic", and that nobody
has decided whether it stays.

## tests/harness/typed-programs/wrong-sets.awk: `if (is_mentioned_elsewhere(words[place]))`

- Not planted: `E0401`, when only the set mentions an imported error type and the name is taken out of the set.
- Answer of check: one `E0401` at the call. The import is not reported as unused.
- Pinned by: `tests/compile-fail/errors/propagation_beside_the_import_of_its_error.otk`

## tests/harness/typed-programs/wrong-sets.awk: `if (!has_callers_outside(position))`

- Not planted: `E0303`, an unused effect of a function that others call.
- Answer of check: one `E0303` at the function, whether its callers list the effect or not. A caller that calls it in a
  condition gets no `E0304`.
- Pinned by: `tests/compile-fail/effects/unused_effect_that_a_caller_lists.otk`,
  `tests/compile-fail/effects/unused_effect_that_a_caller_lacks.otk`,
  `tests/compile-fail/effects/unused_effect_of_a_call_in_requires.otk`

## tests/harness/typed-programs/wrong-sets.awk: `if (has_callers_outside(position) || position in has_error_arms)`

- Not planted: `E0403`, an unused error of a function that others call, or whose errors a `match` names. The condition
  stands in `can_have_other_errors`.
- Answer of check: one `E0403` at the function, whether its callers pass the error on, call it bare or lack an arm for
  the error, also when the functions call each other.
- Pinned by: `tests/compile-fail/errors/unused_error_that_a_caller_passes_on.otk`,
  `tests/compile-fail/errors/unused_error_that_a_caller_propagates.otk`,
  `tests/compile-fail/errors/unused_error_of_a_bare_call.otk`,
  `tests/compile-fail/errors/unused_error_without_an_arm.otk`,
  `tests/compile-fail/errors/bare_call_between_functions_that_call_each_other.otk`

## tests/harness/typed-programs/wrong-sets.awk: `return errors != "" || !((position, position) in is_called_by)`

- Not planted: `E0403`, an unused error of a function that has no errors and calls itself. The condition stands in
  `can_have_other_errors`.
- Answer of check: one `E0403` at the function, with a bare call of itself as well as with `?` on that call.
- Pinned by: `tests/compile-fail/errors/bare_call_of_the_function_itself.otk`,
  `tests/compile-fail/errors/error_of_a_function_that_calls_itself.otk`

## tests/harness/typed-programs/wrong-sets.awk: `if (is_in_test && missing != "")`

- Not planted: `E0301` at an added call of the library in a function. Only a test gets such a call.
- Answer of check: one `E0301` at the call.
- Pinned by: `tests/compile-fail/effects/one_of_two_effects_missing.otk`

## tests/harness/typed-programs/wrong-sets.awk: `module = current_needs == "" ? "" : pick_word(current_needs)`

- Not planted: `E0402` and `E0401` at a call into an imported module that the set does not list.
- Answer of check: `E0301` and `E0402` at the call, or `E0301` and `E0401` when the call has a `?`. There are two
  causes: the effect is not listed, and the error is not handled or not listed.
- Pinned by: `a_missing_effect_does_not_wait_for_other_errors` in `compiler/tests/effect_conformance.rs`,
  `a_call_without_its_effect_and_its_error_gives_both_diagnostics` in the same file

## tests/harness/typed-programs/functions.awk: `} else if (form < 85)`

- Not planted: `E0706` after a `match` that ends a function and returns in every arm.
- Answer of check: one `E0706` at the statement after the `match`.
- Pinned by: `tests/compile-fail/names/code_after_a_match_that_never_ends.otk`

## tests/harness/typed-programs/functions.awk: `} else if (form < 75)`

- Not planted: `E0220` in a function that ends with `return match`. The line is not written down for the removal.
- Answer of check: one `E0220` at the end of the function.
- Pinned by: `tests/compile-fail/types/missing_return.otk`

## tests/harness/typed-programs/functions.awk: `if (text_of_line(return_lines[position]) ~ /^ *return /)`

- Not planted: `E0220`, when the last `return` holds a `match` and takes several lines.
- Answer of check: one `E0220` at the end of the function.
- Pinned by: `tests/compile-fail/types/missing_return.otk`

## tests/harness/typed-programs/functions.awk: `if (has_other_callers(position))`

- Not planted: `E0701` at the name of a function that others call, and `E0703` for functions that only call each other.
- Answer of check: one `E0701` at the declaration, none at the calls. One `E0703` at the first function of the group.
- Pinned by: `tests/compile-fail/names/function_in_camel_case.otk`,
  `tests/compile-fail/names/functions_called_only_by_each_other.otk`

## tests/harness/typed-programs/functions.awk: `if (!((position, position) in is_called_by))`

- Not planted: `E0701` at the name of a function that calls itself.
- Answer of check: one `E0701` at the declaration.
- Pinned by: `tests/compile-fail/names/function_in_camel_case_that_calls_itself.otk`

## tests/harness/typed-programs/functions.awk: `if (parameter == 0)`

- Not planted: `E0206` and `E0210` at the type of `self`.
- Answer of check: one `E0210` for wrong type arguments, one `E0206` for an unknown type. A call of the method on a
  value of a declared type gives no `E0208`, and the method counts as called.
- Pinned by: `tests/compile-fail/types/self_with_wrong_type_arguments.otk`,
  `tests/compile-fail/types/call_of_a_method_of_an_unknown_type.otk`

## tests/harness/typed-programs/constants.awk: `} else if (is_generic(type, "Vec"))`

- Not planted: `E0222` in a constant of any type but `i64`, `Str` and a vector.
- Answer of check: one `E0222` at the value.
- Pinned by: `tests/compile-fail/types/constant_of_a_boolean_from_a_method.otk`

## tests/harness/typed-programs/values.awk: `} else if (form == "place")`

- Not planted: `E0209` and `E0224` at the index of an element that `gather_places` counts as a name: `sizes[0]`,
  `names["text"]`. The index of any other element gets both.
- Answer of check: one `E0209` or one `E0224` at the index.
- Pinned by: `tests/compile-fail/types/index_of_a_wrong_type.otk`, `tests/compile-fail/types/key_of_a_wrong_type.otk`,
  `tests/compile-fail/types/literal_too_large_without_a_type.otk`

## tests/harness/typed-programs/values.awk: `} else if (form == "element")`

- Not planted: `E0405`, `E0213` and `E0214`: a `?`, an index and a call after an element whose index is an expression,
  and a `?` after the name before that index. After an element with the index `[0]` they are planted, because
  `gather_places` counts it as a name.
- Answer of check: one `E0405`, one `E0213` or one `E0214`.
- Pinned by: `tests/compile-fail/errors/propagation_from_an_element.otk`,
  `tests/compile-fail/types/index_of_an_element.otk`, `tests/compile-fail/types/called_element.otk`,
  `tests/compile-fail/errors/propagation_from_a_field.otk`

## tests/harness/typed-programs/values.awk: `} else if (form == "unwrapped_outcome")`

- Not planted: `E0405`, a `?` after the name of a result of `try` before `.unwrap()`.
- Answer of check: one `E0405` at the `?`.
- Pinned by: `tests/compile-fail/errors/propagation_from_a_field.otk`

## tests/harness/typed-programs/values.awk: `if (is_anchored)`

- Not planted: `E0209` in a value beside a bare literal, whose type the value may decide.
- Answer of check: one `E0209` at a value that is no number, with the place of the literal. None, when the literal
  takes the type of the value. An `E0224` at the literal, when it does not fit that type. Beside an `f64` an `E0209` at
  every integer literal, as decided on 2026-12-31.
- Pinned by: `an_integer_literal_takes_the_type_of_a_number_beside_it_and_of_nothing_else` in
  `compiler/tests/type_conformance.rs`, `an_integer_literal_beside_a_fraction_is_reported_at_every_place` in the same
  file, `tests/check-pass/types/literals_beside_values.otk`,
  `tests/compile-fail/types/literal_too_large_before_a_byte.otk`

## tests/harness/typed-programs/values.awk: `if (is_known || position > 1)`

- Not planted: `E0209` in the first element of a vector without an expected type.
- Answer of check: the first element gives the type. One `E0209` at the first element that differs from it, with the
  place of the first one. When another element has the type of the first one, an `E0209` at every element that differs.
  A variable that holds the vector has the wrong type too, and gives an `E0209` at every place that needs the right one.
- Pinned by: `tests/compile-fail/types/element_beside_a_first_element_of_another_type.otk`,
  `tests/compile-fail/types/element_before_two_of_another_type.otk`,
  `one_value_that_shares_the_type_brings_every_wrong_place_back` in `compiler/tests/type_conformance.rs`,
  `tests/compile-fail/types/variable_used_as_another_type.otk`

## tests/harness/typed-programs/values.awk: `if (is_known)`

- Not planted: `E0209` in the value of a `Some` and in the first branch of an `if`, both without an expected type.
- Answer of check: the first branch gives the type. One `E0209` at the first branch that differs from it, with the place
  of the first one. When another branch has the type of the first one, an `E0209` at every branch that differs. A `Some`
  gives none, and the place that uses its value gives one.
- Pinned by: `tests/compile-fail/types/branch_of_another_type.otk`,
  `tests/compile-fail/types/branch_before_two_of_another_type.otk`,
  `one_value_that_shares_the_type_brings_every_wrong_place_back` in `compiler/tests/type_conformance.rs`,
  `tests/compile-fail/types/variable_used_as_another_type.otk`

## tests/harness/typed-programs/values.awk: `} else if (is_known)`

- Not planted: `E0209` in the value of a variable without a type.
- Answer of check: none at the variable, an `E0209` at every place that needs another type.
- Pinned by: `tests/compile-fail/types/variable_used_as_another_type.otk`; the second `E0209` of a variable with two
  uses is a question for the owner.

## tests/harness/typed-programs/values.awk: `if (local > 0 && form < 40)`

- Not planted: `E0209`, `E0205`, `E0213`, `E0214` and `E0405` at a variable that is moved into another one, returned or
  assigned.
- Answer of check: one diagnostic at the name, the same as without a move.
- Pinned by: `tests/compile-fail/types/moved_value_of_a_wrong_type.otk`,
  `tests/compile-fail/names/unknown_variable.otk`, `tests/compile-fail/types/index_of_an_option.otk`,
  `tests/compile-fail/types/called_text.otk`, `tests/compile-fail/errors/try_before_a_name.otk`

## tests/harness/typed-programs/values.awk: `wrong = chance(50) && !is_in_constant ? place_of_another_type(type) : ""`

- Not planted: `E0209` in a constant by the name of a constant of another type.
- Answer of check: one `E0209` at the name.
- Pinned by: `tests/compile-fail/types/constant_from_a_constant_of_another_type.otk`

## tests/harness/typed-programs/values.awk: `if (!is_in_constant)`

- Not planted: `E0405`, a `?` after a name in a constant.
- Answer of check: one `E0222`: a constant holds no such expression at all.
- Pinned by: `tests/compile-fail/types/constant_with_a_mark.otk`

## tests/harness/typed-programs/values.awk: `if (count == 1 || position < count - 1)`

- Not planted: `E0217` for the last of several fields.
- Answer of check: one `E0217` at the literal.
- Pinned by: `tests/compile-fail/types/missing_field.otk`

## tests/harness/typed-programs/places.awk: `if (!is_in_constant && (is_number(type) || type == "bool" || is_declared(type)))`

- Not planted: `E0213` for an index and `E0214` for a call, on a value of a built-in type, an `Id` or a result of `try`,
  on a `Str`, and in a constant.
- Answer of check: one `E0213` for the index of an `Option`, an `Id` or a result of `try`, one `E0214` for a call. In a
  constant one `E0222`. A `Str`, a vector, a map and a pool have an index, so it is no `E0213` there.
- Pinned by: `tests/compile-fail/types/index_of_an_option.otk`, `tests/compile-fail/types/called_text.otk`,
  `tests/compile-fail/types/constant_from_an_element.otk`

## tests/harness/typed-programs/places.awk: `if (!(("module", text) in is_taken))`

- Not planted: `E0214`, a call of a constant, and a call of a variable that has the name of a function.
- Answer of check: one `E0214` at the constant. None at the variable, because the call is a call of the function.
- Pinned by: `tests/compile-fail/types/called_constant.otk`,
  `tests/compile-fail/names/variable_named_like_a_called_function.otk`

## tests/harness/typed-programs/places.awk: `if (place_type[place] != type && has_settled_name(place_local[place]))`

- Not planted: `E0209` by a name of a pattern that nothing has used so far. The generator may still turn it into `_`.
- Answer of check: one `E0209` at the name.
- Pinned by: `tests/compile-fail/types/pattern_name_of_a_wrong_type.otk`

## tests/harness/typed-programs/places.awk: `if (!local_is_moved[position] && !local_is_excluded[position])`

- Not planted: `E0209`, and `E0213` in a string, by the name of a variable that is moved already, or that the same call
  changes: with `mut`, or as the receiver of `push`, `add` and `insert`.
- Answer of check: one `E0209` or one `E0213` at the name, the same as for any other name. The language forbids both
  uses, and `check` has no rules of ownership so far. They will add a second diagnostic, with a cause of its own.
- Pinned by: `tests/compile-fail/types/variable_used_as_another_type.otk`,
  `tests/compile-fail/types/vector_in_a_string.otk`

## tests/harness/typed-programs/scopes.awk: `return has_settled_name(position) ? position : 0`

- Not planted: `E0214`, `E0702` and `E0704` by a name of a pattern that nothing has used so far.
- Answer of check: one `E0214` at the call, one `E0702` at the second declaration, one `E0704` at the name as a
  statement.
- Pinned by: `tests/compile-fail/types/called_pattern_name.otk`,
  `tests/compile-fail/names/variable_named_like_a_pattern_name.otk`,
  `tests/compile-fail/types/pattern_name_that_nobody_takes.otk`

## tests/harness/typed-programs/scopes.awk: `if (local_use_line[position] > 0 && local_uses[position] == 1)`

- Not planted: `E0703` for a variable whose only use stands inside another statement.
- Answer of check: one `E0703` at the declaration.
- Pinned by: `tests/compile-fail/names/unused_variable.otk`

## tests/harness/typed-programs/operators.awk: `if (operator == "/" || operator == "%")`

- Not planted: `E0224`, a literal after `/` or `%` that does not fit the type. A literal after `*`, `+` and `-` gets it.
- Answer of check: one `E0224` at the literal.
- Pinned by: `tests/compile-fail/types/divisor_too_large_for_a_byte.otk`

## tests/harness/typed-programs/operators.awk: `} else if (is_number(type) && chance(25))`

- Not planted: `E0209` in the operand after a bare literal.
- Answer of check: one `E0209` at an operand that is no number. None, when the literal takes the type of the operand.
  Beside an `f64` one `E0209` at the integer literal.
- Pinned by: `an_integer_literal_takes_the_type_of_a_number_beside_it_and_of_nothing_else` in
  `compiler/tests/type_conformance.rs`

## tests/harness/typed-programs/operators.awk: `if (operator == "!")`

- Not planted: a `!` in the place of a `-` before a number.
- Answer of check: one `E0209` at the number, also where a number is expected.
- Pinned by: `tests/compile-fail/types/negation_of_a_number.otk`,
  `tests/compile-fail/types/returned_negation_of_a_number.otk`

## tests/harness/typed-programs/operations.awk: `if (is_outcome(type))`

- Not planted: `E0405`, a `?` after the name of a result of `try` before `.is_ok()` and `.is_err()`.
- Answer of check: one `E0405` at the `?`.
- Pinned by: `tests/compile-fail/errors/propagation_from_a_field.otk`

## tests/harness/typed-programs/operations.awk: `if (is_name_with_fields(place) && !is_printable(place_type[place]) && has_settled_name(place_local[place]))`

- Not planted: `E0213` for a constant, an element and a fresh name of a pattern in a string.
- Answer of check: one `E0213` for the constant and the name. An element gives one `E0005`: a string holds only names
  and field paths.
- Pinned by: `tests/compile-fail/types/constant_vector_in_a_string.otk`,
  `tests/compile-fail/types/pattern_name_in_a_string.otk`, `tests/compile-fail/lexical/element_in_interpolation.otk`

## tests/harness/typed-programs/operations.awk: `if (local > 0 && chance(60))`

- Not planted: `E0209`, `E0205`, `E0213`, `E0214` and `E0405` in an argument with `move` and a name.
- Answer of check: one diagnostic at the name.
- Pinned by: `tests/compile-fail/types/moved_argument_of_a_wrong_type.otk`,
  `tests/compile-fail/names/unknown_argument_after_move.otk`, `tests/compile-fail/types/index_after_move.otk`,
  `tests/compile-fail/types/called_value_after_move.otk`, `tests/compile-fail/errors/mark_after_move.otk`

## tests/harness/typed-programs/calls.awk: `if (first_piece_of_call == first && last_piece_of_call == piece_count && function_errors[last_called] == "")`

- Not planted: a `try` before a value that is not exactly one call, or before a call that can fail.
- Answer of check: one `E0405` before a name, before a comparison and before a call with `?`. One `E0404` before a chain
  whose last call cannot fail.
- Pinned by: `tests/compile-fail/errors/try_before_a_name.otk`, `tests/compile-fail/errors/try_before_a_comparison.otk`,
  `tests/compile-fail/errors/try_before_a_propagated_call.otk`, `tests/compile-fail/errors/try_before_a_chain.otk`

## tests/harness/typed-programs/calls.awk: `} else if (!is_tried)`

- Not planted: a `?` after a call under `try`.
- Answer of check: one `E0405` at the `try`.
- Pinned by: `tests/compile-fail/errors/try_before_a_propagated_call.otk`

## tests/harness/typed-programs/calls.awk: `if (position > 0 && !(("module", local_name[position]) in is_taken))`

- Not planted: `E0214`, when the variable in the place of the function has the name of a function.
- Answer of check: no `E0214`, because the call is a call of that function.
- Pinned by: `tests/compile-fail/names/variable_named_like_a_called_function.otk`

## tests/harness/typed-programs/calls.awk: `if (parameter_mode[called, position] == "mut")`

- Not planted: `E0209` and `E0405` in an argument with `mut`. The condition stands in `put_argument`.
- Answer of check: one `E0209` at the name, one `E0405` at the `?`.
- Pinned by: `tests/compile-fail/types/mutable_argument_of_a_wrong_type.otk`,
  `tests/compile-fail/errors/mark_after_mut.otk`

## tests/harness/typed-programs/calls.awk: `if (position == parameter_count[called])`

- Not planted: `E0216`, when an argument before the last one is left out.
- Answer of check: one `E0216` at the call. The arguments that moved to another place give no `E0209`.
- Pinned by: `tests/compile-fail/types/call_without_its_first_argument.otk`

## tests/harness/typed-programs/matches.awk: `if (place > 0)`

- Not planted: `E0405`, a `?` after a name between `match` and the arms.
- Answer of check: one `E0405` at the `?`. The arms give no diagnostic.
- Pinned by: `tests/compile-fail/errors/propagation_from_a_matched_name.otk`

## tests/harness/typed-programs/matches.awk: `if (is_needed && line_count == arm_line && (position > 1 || purpose != "value"))`

- Not planted: `E0218`, when the arm takes several lines or is the first one of a `match` that gives a value.
- Answer of check: one `E0218` at the `match`, also when only that arm gave the type of a `[]` or a `None`.
- Pinned by: `tests/compile-fail/types/match_without_a_variant.otk`,
  `tests/compile-fail/types/match_on_try_without_ok.otk`,
  `tests/compile-fail/types/missing_arm_that_gives_the_type.otk`

## tests/harness/typed-programs/matches.awk: `if (!is_first_to_raise_its_error(subject, arms[position], raised_before))`

- Not planted: `E0218`, when a function matches on a call of itself, or of a function after it, and the arm for an error
  of this call is the first place that raises the same error.
- Answer of check: one `E0403` at the function, when nothing else raises the error, and no `E0218`. Otherwise one `E0218`
  at the `match`.
- Pinned by: `tests/compile-fail/errors/unused_error_without_an_arm_that_raised_it.otk`,
  `tests/compile-fail/errors/missing_arm_for_an_error_of_the_function_itself.otk`

## tests/harness/typed-programs/matches.awk: `is_needed = arms[count] != "_" || position == count`

- Not planted: the removal of an arm before a last arm `_`. No `E0218` follows, and most programs stay right. An error
  follows only when the arm did something that nothing else does.
- Answer of check: the diagnostic of what is gone. Among others, an `E0706` at the statement after the `match` when the
  arm alone continued, an `E0212`, or an `E0209` at every use, when it alone gave a type, an `E0703`, `E0303` or `E0403`
  when it held the only use of a name, an effect or an error.
- Pinned by: `tests/compile-fail/names/code_after_a_match_that_never_ends.otk`,
  `tests/compile-fail/types/empty_vectors_in_every_arm.otk`,
  `tests/compile-fail/types/variable_used_as_another_type.otk`, `tests/compile-fail/names/unused_parameter.otk`,
  `tests/compile-fail/effects/unused_effect_beside_a_used_one.otk`,
  `tests/compile-fail/errors/unused_error_beside_a_raised_one.otk`; the second `E0209` of a variable with two uses is a
  question for the owner.

## tests/harness/typed-programs/matches.awk: `if (local > 0)`

- Not planted: `E0205`, `E0213` and `E0214` at the name after `match move`.
- Answer of check: one diagnostic at the name.
- Pinned by: `tests/compile-fail/names/unknown_name_after_move.otk`, `tests/compile-fail/types/index_after_move.otk`,
  `tests/compile-fail/types/called_value_after_move.otk`

## tests/harness/typed-programs/matches.awk: `if (!is_finite(subject))`

- Not planted: `E0209`, a literal of another type as a pattern of a `bool` or an `Option`. An enum and a result of `try`
  take the branches above the condition, which do not plant it either.
- Answer of check: one `E0209` at the pattern. The arm that it took the place of is not reported as missing.
- Pinned by: `tests/compile-fail/types/text_as_a_pattern_of_a_boolean.otk`

## tests/harness/typed-programs/matches.awk: `} else if (alternative_count == 1 && word !~ /^Err:/)`

- Not planted: `E0702` and `E0703` by a name in the place of `_`, in one of several alternatives and in the pattern of
  an error.
- Answer of check: one `E0219` at the alternative that lacks the name. When a parameter has the same name, an `E0702` at
  it as well. In the pattern of an error one `E0702` or one `E0703`.
- Pinned by: `tests/compile-fail/types/alternative_without_the_names_of_another.otk`,
  `tests/compile-fail/names/name_of_an_error_named_like_a_parameter.otk`,
  `tests/compile-fail/names/unused_name_of_an_error.otk`; the `E0702` beside the `E0219` is a question for the owner.

## tests/harness/typed-programs/matches.awk: `} else if (is_finite(subject) && subject != "bool" && word != "Ok")`

- Not planted: `E0216` for a payload after `true`, `false`, a number or a text, and for a payload of `Ok` when the call
  gives no value.
- Answer of check: one `E0101` after a literal, because a literal pattern has no parentheses. One `E0216` at `Ok`.
- Pinned by: `tests/compile-fail/syntax/parentheses_after_a_boolean_pattern.otk`,
  `tests/compile-fail/syntax/parentheses_after_a_string_pattern.otk`,
  `tests/compile-fail/types/names_of_ok_without_a_value.otk`

## tests/harness/typed-programs/matches.awk: `if (outer > 0 && outer < first_local[scope_count] && local_name[outer] != "self")`

- Not planted: `E0702` for a name that the same pattern binds twice, and `self` as a name in a pattern.
- Answer of check: one `E0702` at the second name. One `E0101` at `self`, which is a keyword.
- Pinned by: `tests/compile-fail/names/name_bound_twice_in_a_pattern.otk`,
  `tests/compile-fail/syntax/self_in_a_pattern.otk`

## tests/harness/typed-programs/matches.awk: `if (alternative_count == 1)`

- Not planted: `E0703` for a name that every alternative binds and the arm does not use, and `E0702` for such a name
  that a parameter has too.
- Answer of check: one `E0703` or one `E0702` at the first of these names.
- Pinned by: `tests/compile-fail/names/unused_name_in_every_alternative.otk`,
  `tests/compile-fail/names/parameter_name_in_every_alternative.otk`

## tests/harness/typed-programs/matches.awk: `if (is_first && !is_anchored)`

- Not planted: `E0209` in the first arm of a `match` without an expected type.
- Answer of check: the first arm gives the type. One `E0209` at the first arm that differs from it, with the place of
  the first one. When another arm has the type of the first one, an `E0209` at every arm that differs.
- Pinned by: `tests/compile-fail/types/arm_beside_a_first_arm_of_another_type.otk`,
  `tests/compile-fail/types/arm_before_two_of_another_type.otk`,
  `one_value_that_shares_the_type_brings_every_wrong_place_back` in `compiler/tests/type_conformance.rs`

## tests/harness/typed-programs/statements.awk: `if (place > 0)`

- Not planted: `E0405`, a `?` after the name that a `for` goes over.
- Answer of check: one `E0405` at the `?`.
- Pinned by: `tests/compile-fail/errors/propagation_from_a_collection.otk`

## tests/harness/typed-programs/statements.awk: `if (first < first_piece[line_count])`

- Not planted: `E0212`, when the value of the variable takes several lines. The condition stands in
  `offer_missing_type`.
- Answer of check: one `E0212` at the first `[]` or `None`.
- Pinned by: `tests/compile-fail/types/empty_vectors_in_every_arm.otk`

## tests/harness/typed-programs/statements.awk: `if (value == "[]" || value == "None")`

- Not planted: `E0212`, when the `[]` or `None` stands inside another value.
- Answer of check: one `E0212` at the inner value.
- Pinned by: `tests/compile-fail/types/empty_vector_inside_a_vector.otk`

## tests/harness/typed-programs/statements.awk: `if (current_result == "")`

- Not planted: a `return` without a value in a function with a result.
- Answer of check: one `E0209` at the `return`.
- Pinned by: `tests/compile-fail/types/return_without_a_value.otk`

## tests/harness/typed-programs/statements.awk: `if (loop_depth == 0 && !is_in_endless_loop)`

- Not planted: a `break` in the endless loop that ends a function.
- Answer of check: no `E0223`, because the `break` stands in a loop. One `E0220` at the end of the function.
- Pinned by: `tests/compile-fail/types/missing_return_after_a_loop.otk`

## tests/harness/typed-programs/statements.awk: `if (chance(60))`

- Not planted: `E0209` at the end of a range that starts with a bare literal.
- Answer of check: one `E0209` at an end that is no number, one `E0213` at the start for an `f64`, one `E0224` at a
  literal that does not fit the type of the end. None, when the literal takes the type of the end.
- Pinned by: `tests/compile-fail/types/ends_of_a_range_of_different_types.otk`,
  `tests/compile-fail/types/range_to_a_floating_point_number.otk`,
  `tests/compile-fail/types/start_of_a_range_too_large_for_its_end.otk`,
  `tests/check-pass/types/literals_beside_values.otk`

## tests/harness/typed-programs/statements.awk: `if (name != "self")`

- Not planted: `E0702` for a variable with the name `self`.
- Answer of check: one `E0101` at `self`, which is a keyword.
- Pinned by: `tests/compile-fail/syntax/variable_named_self.otk`

## tests/harness/typed-programs/statements.awk: `if (("module", name) in is_taken && !is_visible(name))`

- Not planted: `E0215` by the name of a method, and by the name of a function that a variable has too.
- Answer of check: one `E0205` for the method, whose name stands only after a dot. None for the variable.
- Pinned by: `tests/compile-fail/names/method_as_a_value.otk`,
  `tests/compile-fail/names/variable_named_like_a_called_function.otk`

## tests/harness/typed-programs/standard-modules.awk: `if (module != "mem" && !has_word(imported_modules, module))`

- Not planted: `E0703` for an unused import of `std.mem`.
- Answer of check: one `E0703` at the import.
- Pinned by: `tests/compile-fail/names/unused_import_of_a_module_without_effects.otk`

## tests/harness/typed-programs/specifications.awk: `if (places != "" && is_copyable(current_result) && chance(60))`

- Not planted: `E0209` in an operand of `ensures` that is written as `old(...)`, and `E0405`, a `?` after the name in
  it.
- Answer of check: one `E0209` at the `old`, one `E0405` at the `?`. For a value that cannot be copied one `E0213`.
- Pinned by: `tests/compile-fail/types/old_value_of_another_type.otk`,
  `tests/compile-fail/types/old_value_that_cannot_be_copied.otk`,
  `tests/compile-fail/errors/propagation_from_a_field.otk`

## compiler/tests/generated_set_repairs.rs: `if !function.needs.is_empty() || !function.fails.is_empty()`

- Not planted: an unused effect or an unused error beside names that the function uses.
- Answer of check: one `E0303` at the effect, one `E0403` at the error.
- Pinned by: `tests/compile-fail/effects/unused_effect_beside_a_used_one.otk`,
  `tests/compile-fail/errors/unused_error_beside_a_raised_one.otk`

## compiler/tests/generated_set_repairs.rs: `if !reaches_itself(&functions, position)`

- Not planted: an unused error of a function that reaches itself through calls.
- Answer of check: one `E0402` at the bare call, which has no fix and silences the `E0403`. With `?` on the calls one
  `E0403`.
- Pinned by: `tests/compile-fail/errors/bare_call_of_the_function_itself.otk`,
  `tests/compile-fail/errors/bare_call_between_functions_that_call_each_other.otk`,
  `tests/compile-fail/errors/error_of_functions_that_call_each_other.otk`

## compiler/tests/generated_set_repairs.rs: `if !is_type || others.contains(name)`

- Not planted: an import of an error type that only a removed set mentioned. The test removes the import with the set.
- Answer of check: one `E0401` at the call. The import is not reported as unused.
- Pinned by: `tests/compile-fail/errors/propagation_beside_the_import_of_its_error.otk`

## Constructs without an offer

The generator writes these constructs itself, without the function that offers the error for their neighbours. No
condition holds the error back: it is never planted there. Where `check` finds an error there, it gives one diagnostic,
unless the line says otherwise. Nothing in the generator marks such a construct, so this part holds what the reviews
have found, and it may lack some.

- The methods `.slice`, `.insert`, `.unwrap` after an `Option`, the functions `.new`, `.from` and `mem.replace`: an
  unknown name (`E0208`), another number of arguments (`E0216`), a `?` (`E0404`), and a label (`E0705`) where there is
  an argument to label. The generator offers another number of arguments for `.from` only. Pinned by
  `tests/compile-fail/types/unknown_method_of_a_vector.otk`,
  `tests/compile-fail/types/unknown_function_of_a_vector.otk`,
  `tests/compile-fail/names/unknown_function_of_the_standard_library.otk`,
  `tests/compile-fail/types/too_few_arguments.otk`, `tests/compile-fail/types/insertion_without_a_value.otk`,
  `tests/compile-fail/types/name_of_an_argument_of_a_built_in_function.otk`,
  `tests/compile-fail/errors/propagation_from_a_replacement.otk`,
  `tests/compile-fail/errors/propagation_from_a_call_that_gives_an_option.otk`.
- The methods `.push`, `.add` and the function `.from_bytes`: another number of arguments (`E0216`), a label (`E0705`)
  and a `?` (`E0404`). Pinned by the same cases.
- `debug` and `panic`: another number of arguments (`E0216`), a label (`E0705`) and a `?` (`E0404`). Pinned by
  `tests/compile-fail/types/too_many_arguments.otk`,
  `tests/compile-fail/types/name_of_an_argument_of_a_built_in_function.otk`,
  `tests/compile-fail/errors/propagation_from_a_call_without_errors.otk`.
- `Some` in a value: another number of values (`E0216`) and a label (`E0705`). Pinned by
  `tests/compile-fail/types/two_values_in_an_option.otk`, `tests/compile-fail/types/name_of_the_value_of_an_option.otk`.
- `Some`, `None`, `Ok` and `Err` in a pattern: an unknown name (`E0205`). Pinned by
  `tests/compile-fail/names/bare_variant_in_a_pattern.otk`.
- The type of a struct literal, the type before `.check`, `.from`, `.from_bytes` and of `Str.new`, the base of a
  refinement: an unknown type (`E0206`), and for the base type arguments (`E0210`). Pinned by
  `tests/compile-fail/names/unknown_type_of_a_literal.otk`,
  `tests/compile-fail/names/unknown_type_before_a_variant.otk`,
  `tests/compile-fail/names/unknown_base_of_a_refinement.otk`,
  `tests/compile-fail/types/wrong_arguments_in_a_refinement.otk`.
- The condition of `while`: a value of another type (`E0209`). Pinned by
  `tests/compile-fail/types/number_as_the_condition_of_a_loop.otk`.
- The start of a range and the left operand of an operator: a value of another type. The answer is an `E0213` at the
  value when the operator is not defined for its type, an `E0209` at the value beside `&&` and `||`, and otherwise an
  `E0209` at the other end or operand. An integer literal on the other side takes an integer type from the value: then
  there is no error, an `E0224` at a literal that does not fit, or an `E0209` at the value when another type is expected
  of the whole. Beside an `f64` the literal gets the `E0209`. Pinned by `tests/compile-fail/types/range_of_texts.otk`,
  `tests/compile-fail/types/sum_of_texts.otk`, `tests/compile-fail/types/number_in_a_logical_operator.otk`,
  `tests/compile-fail/types/ends_of_a_range_of_different_types.otk`,
  `tests/compile-fail/types/operands_of_different_types.otk`,
  `tests/compile-fail/types/literal_too_large_beside_a_byte.otk`,
  `an_integer_literal_takes_the_type_of_a_number_beside_it_and_of_nothing_else` in `compiler/tests/type_conformance.rs`.
- A comparison in `requires` and `ensures`: an order of values that have none (`E0213`). Pinned by
  `tests/compile-fail/types/order_of_booleans.otk`.
- A whole condition in `requires`, `ensures` and `where`: a value that is no `bool` (`E0209`). Pinned by
  `tests/compile-fail/types/number_as_a_condition_on_entry.otk`,
  `tests/compile-fail/types/number_as_a_refinement_condition.otk`.
- `result` in `ensures`: an unknown name (`E0205`), a `?` (`E0405`), another type than that of the other operand
  (`E0209`). Pinned by `tests/compile-fail/names/unknown_name_in_a_condition.otk`,
  `tests/compile-fail/errors/propagation_from_a_field.otk`, `tests/compile-fail/types/operands_of_different_types.otk`.
- The condition after `where`: an unknown name (`E0205`), an unknown method (`E0208`), an operand of another type
  (`E0209`), a `?` (`E0405`). Pinned by `tests/compile-fail/names/unknown_name_in_a_condition.otk`,
  `tests/compile-fail/types/unknown_method_of_a_vector.otk`, `tests/compile-fail/types/operands_of_different_types.otk`,
  `tests/compile-fail/errors/propagation_from_a_field.otk`.
- The receiver of `.get`, of a method that changes it and of a method that the program declares, the first argument of
  `mem.replace`, and the left operand in `requires`: a `?` after the name (`E0405`). Pinned by
  `tests/compile-fail/errors/propagation_from_a_field.otk`, `tests/compile-fail/errors/mark_after_mut.otk`.
- `.clone()` and a variant with its payload: a `?` (`E0404`). Pinned by
  `tests/compile-fail/errors/propagation_from_a_call_without_errors.otk`,
  `tests/compile-fail/errors/propagation_from_a_variant.otk`.
- The payload of a variant and the argument of `old`: a label (`E0705`), and for `old` another number of arguments
  (`E0216`). Pinned by `tests/compile-fail/types/name_of_a_value_of_a_variant.otk`,
  `tests/compile-fail/types/name_of_an_argument_of_a_built_in_function.otk`,
  `tests/compile-fail/types/too_many_arguments.otk`.
- A variable before `=`: an index that its type does not have (`E0213`). Pinned by
  `tests/compile-fail/types/index_of_a_struct.otk`.
- The type of an error in a pattern: type arguments (`E0210`). Pinned by
  `tests/compile-fail/types/arguments_of_a_struct.otk`.
- A name in an alternative before the last one: another name (`E0219`). Pinned by
  `tests/compile-fail/types/first_alternative_without_a_name.otk`.
- The `return` inside the endless loop at the end of a function: a statement after it (`E0706`). Pinned by
  `tests/compile-fail/names/code_after_return.otk`.
- The call that a function makes for an effect it lists: a `try` before a call that cannot fail (`E0404`). Pinned by
  `tests/compile-fail/errors/try_of_a_call_without_errors.otk`.
- The value after `match`: a value of another type (`E0209`). The answer is one `E0209` at the first pattern that has
  another type. When some pattern has the type of the value, an `E0209` at every pattern that has another one. Pinned by
  `tests/compile-fail/types/option_pattern_on_a_number.otk`,
  `tests/compile-fail/types/value_of_another_type_than_its_patterns.otk` and
  `the_value_after_match_gives_the_type_of_its_patterns` in `compiler/tests/type_conformance.rs`.
- The argument of `.from`: a value that is no integer (`E0209`). Pinned by
  `tests/compile-fail/types/argument_of_a_wrong_type.otk`.
- A literal in a pattern: one that does not fit the type (`E0224`). Pinned by
  `tests/compile-fail/types/literal_pattern_too_large_for_a_byte.otk`.
- The lines that the generator writes as a whole: the pair of functions that call each other, `debug(x)` and
  `assert x == x` for a name without another use, `assert mem.replace(mut slot, 2) < slot` in a test. The other
  constructs of the same kinds get their errors.
- The receiver of a method: a value of another type (`E0208`). Pinned by
  `tests/compile-fail/types/method_of_another_built_in_type.otk`.
- The operand of `-` and of `!`: a value of another type (`E0213` and `E0209`). Pinned by
  `tests/compile-fail/types/negated_text.otk`, `tests/compile-fail/types/negation_of_a_number.otk`.
- The value after `fail`: a value of another type (`E0401`). Pinned by
  `tests/compile-fail/errors/fail_with_another_type.otk`.
