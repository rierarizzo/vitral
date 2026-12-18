# Skill evals

Maintenance notes for `vitral`:

- `triggers.json` contains 20 trigger queries with `should_trigger` labels.
  Run them against a fresh session with the skill installed, 3 runs per query,
  and keep a train/validation split when changing the frontmatter description.
- `evals.json` contains end-to-end tasks. Run each in a clean temporary
  project outside the Vitral repository with only `vitral-ui` available, then
  compare results with and without the skill.
- Check command output, source diffs and accessibility/keyboard behavior, not
  only the final summary. Add new concrete failures to the reference files
  when they reveal a repeated mistake.
