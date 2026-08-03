# Purpose

This project is a CLI utility for mass-scraping language sites (Kyiv Dictionary, Wikitionary) for information about Ukrainian words.

The output is Anki flash card deck files for learning Ukrainian, aimed for speakers proficient in English.

# Harness details

Check .claude/fishing.txt for details on the safety hooks, if at any point you need more privileges, stop and ask for them. Use the grep-glob MCP instead of ls/grep. Note: Memories are NOT available. Local files are used to keep track of progress.

As the first thing, verify that everything is in working order. Ask the user for help if it isn't.

# Code style

The project is in Rust. Prefer to use `cargo add` to add packages to get the latest versions. Use community-standard packages rather than custom solutions. For any error handling within the project, use the Rootcause crate.

Don't define custom error types, just use .context("explanation"), because the errors should be printed to terminal anyway.

Try to avoid creating very large rust files, and instead refactor into appropriate separate concerns when convenient. Keep unit tests in separate files from the code being tested to avoid clutter.

Try to avoid using very long chains of method invocations. Consider whether complex iteration expressions can be written simpler as loops.


Rustanalyzer LSP plugin is available.

# Workflow

Detailed description of the project's details are in the SPEC.md file.

Note any interpretations made during implementation by copying over the file to NOTES/SPEC.md and adding points there for each heading.

Begin by listing out key features/libraries that need implementing and in which order in a TODO.md file in the NOTES/ directory. Once an overall design plan has been created, ask the user for feedback and go/no-go on the plan.

Keep track of progress in detailed fashion using central TODO.md, and sub-files for complex steps.

For each feature and library of the program, prefer to choose simpler solutions. Document design decisions made about each feature.

If a major design decision needs to be made, stop and consult the user, propose the different solutions with brief list of pros/cons. When a design decision is made by the user, document it the same as other design decisions.