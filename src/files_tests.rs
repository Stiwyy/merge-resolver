use std::fs;

use super::*;
use crate::doc::OUT;

fn entry(path: &str, status: Status) -> Entry {
    Entry {
        path: path.into(),
        status,
    }
}

/// A fresh, empty directory for a test.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "merge-resolver-files-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// What git puts into its directories for `git difftool -d`: the old files
/// as copies, the new ones as links into the working tree.
struct Dirs {
    root: PathBuf,
    old: PathBuf,
    new: PathBuf,
}

impl Dirs {
    fn new(name: &str) -> Dirs {
        let root = scratch(name);
        let (old, new) = (root.join("left"), root.join("right"));
        fs::create_dir_all(&old).unwrap();
        fs::create_dir_all(&new).unwrap();
        Dirs { root, old, new }
    }

    fn linked(&self, rel: &str, text: &str) {
        put(&self.root.join("work"), rel, text);
        let link = self.new.join(rel);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(self.root.join("work").join(rel), link).unwrap();
    }

    fn work(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join("work").join(rel)).unwrap()
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// `src/app.rs` changed, `README` changed, `new.txt` added, `gone.txt` deleted.
fn sample(name: &str) -> (Dirs, DirDiff) {
    let d = Dirs::new(name);
    put(&d.old, "src/app.rs", "a\nb\n");
    d.linked("src/app.rs", "a\nB\n");
    put(&d.old, "README", "x\n");
    d.linked("README", "y\n");
    d.linked("new.txt", "n\n");
    put(&d.old, "gone.txt", "g\n");
    put(&d.old, "same.txt", "s\n");
    d.linked("same.txt", "s\n");
    let dd = DirDiff::open(&d.old, &d.new, false).unwrap();
    (d, dd)
}

fn feed(dd: &mut DirDiff, keys: &str) {
    let mut chars = keys.chars();
    while let Some(c) = chars.next() {
        let key = if c == '<' {
            let name: String = chars.by_ref().take_while(|&c| c != '>').collect();
            match name.as_str() {
                "cr" => Key::Enter,
                "esc" => Key::Esc,
                n if n.starts_with("c-") => Key::Ctrl(n.chars().nth(2).unwrap()),
                n => panic!("unknown key <{n}>"),
            }
        } else {
            Key::Char(c)
        };
        dd.handle_key(key);
    }
}

fn shown(dd: &DirDiff) -> String {
    dd.entries[dd.current].path.display().to_string()
}

fn is_error(dd: &DirDiff) -> bool {
    dd.app().message.as_ref().is_some_and(|m| m.1)
}

#[test]
fn only_files_that_differ_are_listed() {
    let (_d, dd) = sample("listed");
    let listed: Vec<(String, Status)> = dd
        .entries
        .iter()
        .map(|e| (e.path.display().to_string(), e.status))
        .collect();
    assert_eq!(
        listed,
        [
            ("src/app.rs".into(), Status::Modified),
            ("README".into(), Status::Modified),
            ("gone.txt".into(), Status::Deleted),
            ("new.txt".into(), Status::Added),
        ]
    );
}

#[test]
fn directories_without_differences_are_an_error() {
    let d = Dirs::new("none");
    put(&d.old, "a", "same\n");
    d.linked("a", "same\n");
    assert!(DirDiff::open(&d.old, &d.new, false).is_err());
}

#[test]
fn the_tree_lists_directories_first_and_joins_single_child_directories() {
    let (_, rows) = tree(vec![
        entry("z.txt", Status::Added),
        entry("lib/deep/inner/x.rs", Status::Modified),
        entry("lib/a.rs", Status::Deleted),
    ]);
    let lines: Vec<(usize, &str, bool)> = rows
        .iter()
        .map(|r| (r.depth, r.name.as_str(), r.file.is_some()))
        .collect();
    assert_eq!(
        lines,
        [
            (0, "lib", false),
            (1, "deep/inner", false),
            (2, "x.rs", true),
            (1, "a.rs", true),
            (0, "z.txt", true),
        ]
    );
}

#[test]
fn files_are_switched_from_the_panes_and_from_the_tree() {
    let (_d, mut dd) = sample("switch");
    assert_eq!(shown(&dd), "src/app.rs");
    feed(&mut dd, "]f");
    assert_eq!(shown(&dd), "README");
    feed(&mut dd, "[f[f");
    assert_eq!(shown(&dd), "src/app.rs");
    assert!(!is_error(&dd), "a message, not an error, at the first file");
    // ^h only enters the tree from the old file.
    feed(&mut dd, "<c-h>");
    assert!(!dd.tree_focus);
    feed(&mut dd, "<c-h>");
    assert!(dd.tree_focus);
    feed(&mut dd, "jj");
    assert_eq!(shown(&dd), "gone.txt");
    feed(&mut dd, "G");
    assert_eq!(shown(&dd), "new.txt");
    feed(&mut dd, "<cr>");
    assert!(!dd.tree_focus);
}

#[test]
fn working_tree_files_can_be_changed_and_others_not() {
    let (_d, mut dd) = sample("editable");
    assert!(dd.app().editable);
    feed(&mut dd, "]f]f");
    assert_eq!(shown(&dd), "gone.txt");
    assert!(!dd.app().editable);
}

#[test]
fn changes_survive_switching_files_and_block_quitting() {
    let (d, mut dd) = sample("unsaved");
    assert_eq!(dd.app().pane, OUT);
    feed(&mut dd, "L]f");
    assert!(dd.modified(0));
    feed(&mut dd, "q");
    assert_eq!(dd.quit, None);
    assert!(is_error(&dd));
    feed(&mut dd, "[f");
    assert_eq!(dd.app().doc.lines, ["a", "b"]);
    feed(&mut dd, ":wqa<cr>");
    assert_eq!(dd.quit, Some(0));
    assert_eq!(d.work("src/app.rs"), "a\nb\n");
}

#[test]
fn qa_bang_quits_without_writing() {
    let (d, mut dd) = sample("discard");
    feed(&mut dd, "L]f:qa!<cr>");
    assert_eq!(dd.quit, Some(0));
    assert_eq!(d.work("src/app.rs"), "a\nB\n");
}

#[test]
fn wa_writes_every_changed_file() {
    let (d, mut dd) = sample("write-all");
    feed(&mut dd, "L]fL:wa<cr>");
    assert_eq!(dd.quit, None);
    assert_eq!(d.work("src/app.rs"), "a\nb\n");
    assert_eq!(d.work("README"), "x\n");
    assert!(!dd.modified(0) && !dd.modified(1));
}

#[test]
fn the_tree_is_drawn_left_of_the_panes() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let (_d, mut dd) = sample("draw");
    feed(&mut dd, "L");
    let mut t = Terminal::new(TestBackend::new(90, 12)).unwrap();
    t.draw(|f| crate::ui::draw_dir(f, &mut dd)).unwrap();
    let buf = t.backend().buffer();
    let row = |y: u16| -> String { (0..90).map(|x| buf[(x, y)].symbol()).collect() };
    assert!(row(0).starts_with(" Files  4"), "{:?}", row(0));
    assert!(row(1).starts_with(" src/ "), "{:?}", row(1));
    assert!(row(2).starts_with("   app.rs [+]"), "{:?}", row(2));
    assert!(row(3).starts_with(" README "), "{:?}", row(3));
    assert!(row(0).contains("│ Old  src/app.rs"), "{:?}", row(0));
}

#[test]
fn autosave_writes_a_file_when_another_is_shown_and_on_quitting() {
    let (d, _) = sample("autosave");
    let mut dd = DirDiff::open(&d.old, &d.new, true).unwrap();
    feed(&mut dd, "L]f");
    assert_eq!(d.work("src/app.rs"), "a\nb\n");
    assert!(!dd.modified(0));
    feed(&mut dd, "Lq");
    assert_eq!(dd.quit, Some(0));
    assert_eq!(d.work("README"), "x\n");
}
