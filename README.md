# merge-resolver

A three-pane terminal merge tool for `git mergetool`, modelled on IntelliJ's merge dialog and driven by vim keys.

```
 Local                  │ Result                 │ Incoming
»  14  lat_dms = ...    │●  14  "#{latitude}..." │«  14  lat_dir = ...
```

The left pane shows your local version, the right pane the incoming one, and the middle pane the editable result.

## Build

Requires Rust 1.88 or newer (`rustup update stable`) and a C compiler, which builds the regex engine of the syntax highlighter.

```sh
cargo build --release
```

The binary is written to `target/release/merge-resolver`. It has no runtime dependencies, so you can copy it anywhere on your `PATH`.

## Install

To build and copy it to `~/.cargo/bin` in one step:

```sh
cargo install --path .
```

Add to `~/.gitconfig`:

```ini
[merge]
    tool = merge-resolver
[mergetool "merge-resolver"]
    cmd = merge-resolver "$BASE" "$LOCAL" "$REMOTE" "$MERGED"
    trustExitCode = true
```

Then run `git mergetool` during a conflicted merge, rebase or cherry-pick.

## Diff tool

With `--diff` it compares two files side by side instead, like IntelliJ's diff dialog: the old version on the left, the new one on the right.

```ini
[diff]
    tool = merge-resolver
[difftool "merge-resolver"]
    cmd = merge-resolver --diff "$LOCAL" "$REMOTE" "$MERGED"
[difftool]
    prompt = false
    trustExitCode = true
```

Then `git difftool` (or `git difftool HEAD~3`, `git difftool --staged`, …) opens one file after the other.

Added lines are green, changed lines blue and deleted lines gray, with the changed words marked. `n` / `N` jump between differences.

- `L` replaces the difference under the cursor with the old version. Select lines first (`V`, then `j` / `k`) and `L` takes the old version of just those lines.
- `<space>L` takes the whole old file.
- Editing keys in the old pane (`i`, `o`, `x`, `dd`, `p`, …) edit the new file on the same row; the old file never changes.
- `:w` saves; `u` undoes a change, including an `L`.

With `--autosave`, the new file is written when you quit (and, with a file tree, when you switch to another file), so `q` never asks you to save:

```ini
[difftool "merge-resolver"]
    cmd = merge-resolver --diff --autosave "$LOCAL" "$REMOTE" "$MERGED"
```

Comparing two commits shows a read-only copy instead.

`q` or `:q` closes the file and moves on to the next one; `:q!` discards unsaved changes, and `:cq` stops `git difftool` from showing the remaining files.

### All changed files at once

`git difftool -d` (`--dir-diff`) opens every changed file in one window instead of one after the other. A tree on the left lists only the files that differ: added ones green, changed ones blue, deleted ones gray, and `[+]` marks unsaved changes.

The keys for the tree are listed under [Diff tool keys](#diff-tool-keys).

Each file keeps its changes and undo history while you look at others. `q` refuses to quit while any file has unsaved changes, unless `--autosave` writes them. Files of the working tree can be edited as above; git links them into its temporary directory, so `:w` writes the real file.

To make it the default, add an alias such as `dt = difftool -d` to the `[alias]` section of `~/.gitconfig`.

## Keys

The conflict under the cursor is highlighted in all three panes and is the target of the conflict keys, whichever pane you are in.

Local changes are purple and incoming changes blue. The result pane tints the lines a change would replace: red while both sides can still land there, otherwise in the colour of the one side that can.

`^x` means Ctrl+x. `<space>?` (or `:help`) shows the keys inside the tool.

### Conflicts

| Key | Action |
|---|---|
| `n` / `N` | Next / previous unresolved conflict |
| `]c` / `[c` | Next / previous change, resolved or not |
| `L` / `R` | Accept left / right; `LR` or `RL` takes both in that order |
| `XL` / `XR` | Ignore left / right |
| `XX` | Ignore both and keep the result as it is (also marks a conflict you fixed by hand as resolved) |
| `u` / `^r` | Undo / redo |

### The `<space>` menu

| Key | Action |
|---|---|
| `<space>a` | Apply all non-conflicting changes |
| `<space>l` / `<space>r` | Apply the non-conflicting changes from the left / right only |
| `<space>m` | Resolve simple conflicts automatically |
| `<space>L` / `<space>R` | Take the whole left / right file as the result |
| `<space>u` | Reset the change under the cursor to the base |
| `<space>w` | Toggle word-level highlighting |
| `<space>?` | Show all keys |

### Panes

| Key | Action |
|---|---|
| `^h` / `^l` | Pane to the left / right |
| `^w h` / `^w l` | Pane to the left / right |
| `^w w` | Next pane, wrapping around |

### Diff tool keys

The same keys work when comparing two files with `--diff`, except for these:

| Key | Action |
|---|---|
| `n` / `N`, `]c` / `[c` | Next / previous difference |
| `L` | Replace the difference under the cursor with the old version |
| `L` in visual mode | Take the old version of the selected lines only, from either pane |
| `<space>L` | Take the whole old file |
| `<space>w` / `<space>?` | Word-level highlighting / all keys |
| `^h` / `^l` | Old / new file |
| editing keys in the old pane | Edit the new file on the same row |
| `q` | Quit, like `:q`; with `--autosave` it writes first |
| `R`, `X…`, `<space>a` `l` `r` `m` `R` `u` | Not available: a diff has only one side to take from (`u` undoes a take) |

With `git difftool -d`, the file tree adds:

| Key | Action |
|---|---|
| `]f` / `[f` | Next / previous file |
| `^h`, `^w h` | From the old file into the tree |
| `j` / `k`, `^n` / `^p`, arrow keys | In the tree: show the next / previous file |
| `g` / `G`, `Home` / `End` | In the tree: show the first / last file |
| `l`, `Enter`, `^l`, `Tab`, `Esc` | Back from the tree to the differences |
| `:` | Leave the tree and type a command |
| `q` | Quit, refused while any file has unsaved changes |

## Syntax highlighting

Code is coloured in all three panes. The language follows from the name of the merged file, or from its `#!` line if the name says nothing.

Ruby, JavaScript, TypeScript, Bash, SQL, Swift, Rust, C, C++, Objective-C, CSS, HTML, ERB, JSON and YAML are tested; the grammars of [bat](https://github.com/sharkdp/bat) for other languages are built in as well. A YAML file with `<%` tags in it is read as YAML with embedded Ruby, so a Rails `database.yml` works whether or not it ends in `.erb`. A `.h` file is Objective-C if it contains `@interface`, `@protocol`, `@implementation` or `#import`, and C++ otherwise.

To add a language, put its `.sublime-syntax` file into `syntaxes/` and rebuild.

## Saving and quitting

| Command | Effect |
|---|---|
| `:w` | Write the result |
| `:wq`, `ZZ` | Write and quit; refused while conflicts are unresolved |
| `:wq!` | Write and quit regardless |
| `:q`, `ZQ` | Quit, keeping whatever was last written |
| `:cq` | Quit and report failure to git |
| `:wa` | Diff tool with a file tree: write every changed file |
| `:wqa`, `:xa` | Diff tool with a file tree: write every changed file and quit |
| `:qa!`, `:q!` | Diff tool: quit, discarding unsaved changes |
| `:help` | Show all keys |

The exit code is 0 only if the result was written at least once, so git treats a quit without writing as an unresolved file.

## Behaviour

- The result starts as the base: nothing is applied for you. Accept non-conflicting changes one by one, or apply them all with `<space>a` (`<space>l` / `<space>r` for one side only). Pass `--auto-apply` to have them applied on start.
- Changes to adjacent lines count as one conflict, as they do in git.
- A conflict you fix by hand is marked resolved with `XX`.
- Line endings and a missing final newline are preserved.
- Colours are tuned for dark terminals, with a 256-colour fallback when `COLORTERM` does not announce truecolor.

## Development

```sh
cargo test
cargo clippy --all-targets
```
