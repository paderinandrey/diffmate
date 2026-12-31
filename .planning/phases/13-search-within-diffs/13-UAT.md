---
status: testing
phase: 13-search-within-diffs
source: [13-01-SUMMARY.md]
started: 2026-12-30T23:16:00Z
updated: 2026-12-30T23:50:52Z
---

## Current Test

number: 7
name: Приёмка повторного ревью на PR #4
expected: |
  [Тестовый PR #4](https://github.com/paderinandrey/diffmate-fixtures/pull/4) · `ab478ab` → `5e04b8f` · два ревью Codex.

  `/` нашёл `_TOTAL` в трёх файлах. `n` и `N` прошли по кругу. Текст замечания и код из следующего пуша в старый поиск не попали.
  `V` сохранил отметки у `baskets.py` и `shipping.py`. Изменённый `discounts.py` и новый `returns.py` остались без отметок.
  `C` показал новое замечание о возврате, оставшуюся ошибку корзины и исправленную скидку. Отклонённая ошибка доставки осталась `Uncertain`, а не `Fixed`.

  Сборка и 30 профильных тестов прошли. На GitHub не опубликовано ни одного ревью.
  При быстром `↑` + `V` или `↑` + `↑` второе нажатие до перерисовки должно быть отклонено с подсказкой `Key ignored. Check the selection and try again.` После перерисовки `V` должно менять отметку выбранного файла.

  Принимаем результаты повторного ревью и подсказку при быстром вводе?
awaiting: user response

## Tests

### 1. Search across the saved patch
expected: A query jumps across the saved patch and wraps with `n`.
result: pass
source: automated
coverage_id: D1
verification: `diff_search_jumps_across_saved_patch`

### 2. Match only saved patch text
expected: Match saved code, hunk headers and both paths, excluding notes and UI text.
result: pass
source: automated
coverage_id: D2
verification: `diff_search_matches_saved_patch_only_in_the_draft`, `diff_search_matches_saved_patch_only`

### 3. Empty queries and misses
expected: The prompt stays open on empty input or a miss. Typing `q` does not quit.
result: pass
source: automated
coverage_id: D3
verification: `diff_search_prompt_stays_on_empty_and_miss`

### 4. Search a real draft after a push
expected: The open draft searches its own saved patch, not an unreviewed head.
result: pass
source: automated
verification: In the release TUI, `_TOTAL` cycled through three files in both directions. Searching for `qualifying` from a finding returned `No matches`. `refund_total` missed on the first draft after the push and matched once on the second.

### 5. Carry viewed marks across reviews
expected: Marks follow identical file patches even when a new file changes their order.
result: pass
source: automated
verification: Marked all three files with `V`. The second tree showed `2 viewed` out of four. Only `baskets.py` and `shipping.py` retained their marks.

### 6. Compare code and findings without publishing
expected: Only evidence of a fix moves a finding to Fixed. A continuing finding needs a new decision.
result: pass
source: automated
verification: `C` showed New (returns), Remaining (basket), Fixed (discount changed from addition to subtraction), Uncertain (dropped shipping issue, unchanged code). Tab showed only discounts.py and returns.py. Both current findings stayed undecided. SQLite had no publications. GitHub reported zero reviews and zero review threads.

### 7. Приёмка повторного ревью на PR #4
expected: Confirm the search, viewed marks and comparison results for the two reviewed revisions.
result: [pending]

## Summary

total: 7
passed: 6
issues: 0
pending: 1
skipped: 0
blocked: 0

## Observations

- [Fixture PR #4](https://github.com/paderinandrey/diffmate-fixtures/pull/4) remained a draft. Release build `7d9db3f` ran in an isolated home with watch off. The Grok attempt hit its weekly quota before creating a draft. The owner authorized two Codex reviews for this fixture only. The temporary permission was removed after both succeeded.
- Sending Up and `V` together twice changed the selected file without changing its mark. Up twice in a single batch also moved the focus once. The input guard rejected the second key with `the open draft changed` even though the draft ID and head stayed the same. Pressing `V` after the selection appeared worked. See `src/tui/input.rs` and `src/tui.rs`.

## Gaps

[none yet]
