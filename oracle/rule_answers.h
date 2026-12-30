#pragma once
#include <stdio.h>

// One line for each question put to the original game:
//   rule, arguments, state (address=byte,...), part of the answer, value
// The state is otherwise empty. crates/z3-verify/src/rule_answers.rs asks the
// quest the same and compares.
void answer_from_overworld(void);
void answer_from_sprites(void);
void answer_from_rooms(void);
void answer_from_story(void);
