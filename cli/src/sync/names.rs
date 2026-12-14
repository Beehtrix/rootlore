// 手元の名前。GitHub では使えても、この OS では作れない名前（Windows の、パスの各段の末尾の空白・ドット）は、
// 末尾の空白とドットを外した名前で手元に置き、「GitHub のパス -> 手元のパス」を状態（state.json の local_names）に残す。
// 計画（plan.rs）と GitHub とのやりとりは GitHub のパスのままで、手元のファイルに触る所だけがここで読み替える。
// 一度決めた手元の名前は、GitHub にそのパスがある間（または前回そろえた記録にある間）持ち続ける。
// あとから同じ名前のファイルが GitHub にできても、そちらを保留にする（手元のファイルの持ち主を入れ替えない）。
// 外した名前がほかのパスと重なる、または末尾の空白・ドットのほかに使えない文字や予約名があるものは、これまでどおり触らない。
// Mac と Linux ではすべて置けるので、対応表は空のまま（同じリポジトリでも、機械ごとに手元の名前が違ってよい）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::plan::Shas;
use super::rules::Scope;
use super::scan::{self, Seen};
use super::state::{FileState, SyncState};
use crate::Result;

/// GitHub のパス -> 手元のパス（違うものだけ）
pub type LocalNames = BTreeMap<String, String>;

/// 手元に置かない理由
#[derive(Debug, Clone, PartialEq)]
pub enum NameHold {
    /// 末尾の空白・ドットを外しても、この OS では作れない（< > : などの文字、CON などの予約名）
    Unstorable,
    /// 手元の名前（local）が、ほかのファイルやフォルダと重なる
    Taken { local: String },
}

/// この周回の手元の名前
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Names {
    pub local: LocalNames,
    pub held: BTreeMap<String, NameHold>,
}

/// パスの各段の末尾の空白とドットを外す（「Codex委譲判断 /a.md」->「Codex委譲判断/a.md」）
pub fn trim_name(path: &str) -> String {
    path.split('/').map(|s| s.trim_end_matches([' ', '.'])).collect::<Vec<_>>().join("/")
}

/// GitHub のパスの、手元での場所
pub fn here<'a>(names: &'a LocalNames, path: &'a str) -> &'a str {
    names.get(path).map_or(path, String::as_str)
}

impl Names {
    /// 前回の対応表（prev）と、前回そろえたパス（base）・GitHub のパス（remote）から、この周回の手元の名前を決める。
    /// storable はこの OS で手元に置けるパスか（テストでは Windows の決まりを渡す）
    pub fn settle(prev: &LocalNames, base: &Shas, remote: &Shas, storable: fn(&str) -> bool) -> Names {
        let paths: BTreeSet<&String> = base.keys().chain(remote.keys()).collect();
        let mut names = Names::default();
        // 手元の名前（小文字）。前回決めた名前は、GitHub のパスがまだあるあいだ持ち続ける
        let mut taken: BTreeSet<String> = BTreeSet::new();
        for (path, local) in prev {
            let keep = paths.contains(path) && !storable(path) && storable(local) && *local == trim_name(path);
            if keep && taken.insert(local.to_lowercase()) {
                names.local.insert(path.clone(), local.clone());
            }
        }
        // そのまま置けるパスのうち、前回決めた手元の名前と重なるものは保留にする
        for path in paths.iter().filter(|p| storable(p)) {
            if taken.contains(&path.to_lowercase()) {
                names.held.insert(path.to_string(), NameHold::Taken { local: path.to_string() });
            }
        }
        let used: BTreeSet<String> = paths.iter().filter(|p| storable(p)).map(|p| p.to_lowercase()).chain(taken).collect();
        // 新しく名前を決めるもの。外した名前（大文字小文字は区別しない）ごとにまとめ、2つ以上が同じ名前になるなら、どれも置かない
        let mut fresh: BTreeMap<String, Vec<&String>> = BTreeMap::new();
        for path in paths.iter().filter(|p| !storable(p) && !names.local.contains_key(p.as_str())) {
            fresh.entry(trim_name(path).to_lowercase()).or_default().push(path);
        }
        for (lower, group) in fresh {
            for path in &group {
                let local = trim_name(path);
                let hold = if !storable(&local) {
                    Some(NameHold::Unstorable)
                } else if group.len() > 1 || used.contains(&lower) {
                    Some(NameHold::Taken { local: local.clone() })
                } else {
                    None
                };
                match hold {
                    Some(hold) => {
                        names.held.insert(path.to_string(), hold);
                    }
                    None => {
                        names.local.insert(path.to_string(), local);
                    }
                }
            }
        }
        names
    }

    pub fn here<'a>(&'a self, path: &'a str) -> &'a str {
        here(&self.local, path)
    }
}

/// 前回の記録を、手元のパスで引けるようにする（走査で、変わっていないファイルの SHA の計算を省くため）
fn known_here(files: &BTreeMap<String, FileState>, names: &LocalNames) -> BTreeMap<String, FileState> {
    files.iter().map(|(p, f)| (here(names, p).to_string(), f.clone())).collect()
}

/// 手元のパスで集めた走査の結果を、GitHub のパスにする
pub fn to_github(raw: BTreeMap<String, Seen>, names: &LocalNames) -> BTreeMap<String, Seen> {
    let back: BTreeMap<&str, &str> = names.iter().map(|(p, l)| (l.as_str(), p.as_str())).collect();
    raw.into_iter().map(|(local, seen)| (back.get(local.as_str()).map_or(local, |p| p.to_string()), seen)).collect()
}

/// 手元を走査する（パスは手元のまま）。known は記録（GitHub のパス）
pub fn scan_here(folder: &Path, known: &BTreeMap<String, FileState>, names: &LocalNames, scope: Scope) -> Result<BTreeMap<String, Seen>> {
    scan::scan(folder, &known_here(known, names), scope)
}

/// 状態の対応表で、手元を GitHub のパスで走査する（常駐と status が、周回と同じ読み方をするため）
pub fn scan_synced(folder: &Path, state: &SyncState, scope: Scope) -> Result<BTreeMap<String, Seen>> {
    Ok(to_github(scan_here(folder, &state.files, &state.local_names, scope)?, &state.local_names))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local_name::windows_path_ok;

    fn shas(paths: &[&str]) -> Shas {
        paths.iter().map(|p| (p.to_string(), "s".to_string())).collect()
    }

    fn names(pairs: &[(&str, &str)]) -> LocalNames {
        pairs.iter().map(|(p, l)| (p.to_string(), l.to_string())).collect()
    }

    #[test]
    fn trailing_spaces_and_dots_are_trimmed_per_segment() {
        assert_eq!(trim_name("3_Resources/03_エージェント・開発/Codex委譲判断 /codexit スキル.md"), "3_Resources/03_エージェント・開発/Codex委譲判断/codexit スキル.md");
        assert_eq!(trim_name("a. /b./c.md. "), "a/b/c.md");
        assert_eq!(trim_name("ok/x.md"), "ok/x.md");
    }

    /// Windows の決まりでは、末尾の空白・ドットだけが原因のものに手元の名前を付け、ほかは保留にする
    #[test]
    fn windows_names_are_trimmed_unless_they_clash_or_stay_unusable() {
        let remote = shas(&["Folder /a.md", "x./b.md", "dup /c.md", "dup./c.md", "taken /d.md", "taken/d.md", "TAKEN2 /e.md", "taken2/e.md", "bad? /f.md", "CON /g.md", "... /h.md", "ok.md"]);
        let got = Names::settle(&LocalNames::new(), &Shas::new(), &remote, windows_path_ok);
        assert_eq!(got.local, names(&[("Folder /a.md", "Folder/a.md"), ("x./b.md", "x/b.md")]));
        let held: Vec<(&str, NameHold)> = got.held.iter().map(|(p, h)| (p.as_str(), h.clone())).collect();
        let taken = |l: &str| NameHold::Taken { local: l.into() };
        assert_eq!(
            held,
            vec![
                ("... /h.md", NameHold::Unstorable),
                ("CON /g.md", NameHold::Unstorable),
                ("TAKEN2 /e.md", taken("TAKEN2/e.md")),
                ("bad? /f.md", NameHold::Unstorable),
                ("dup /c.md", taken("dup/c.md")),
                ("dup./c.md", taken("dup/c.md")),
                ("taken /d.md", taken("taken/d.md")),
            ]
        );
        // そのまま置ける側（taken/d.md など）は保留にしない
        assert!(!got.held.contains_key("taken/d.md") && !got.held.contains_key("ok.md"));
        // Mac と Linux（すべて置ける）では、何も変えない
        assert_eq!(Names::settle(&LocalNames::new(), &Shas::new(), &remote, |_| true), Names::default());
    }

    /// 一度決めた名前は持ち続ける。あとから同じ名前が GitHub にできたら、そちらを保留にする
    #[test]
    fn a_name_once_given_is_kept_and_a_later_same_name_is_held() {
        let prev = names(&[("A /x.md", "A/x.md")]);
        let got = Names::settle(&prev, &shas(&["A /x.md"]), &shas(&["A /x.md", "a/X.md"]), windows_path_ok);
        assert_eq!(got.local, prev);
        assert_eq!(got.held.get("a/X.md"), Some(&NameHold::Taken { local: "a/X.md".into() }));
        // GitHub と前回の記録の両方から消えたら、対応も外す
        let got = Names::settle(&prev, &Shas::new(), &shas(&["a/X.md"]), windows_path_ok);
        assert_eq!(got, Names::default());
        // 前回の記録に残っていれば（GitHub で消えて、手元をまだ片付けていない）、持ち続ける
        assert_eq!(Names::settle(&prev, &shas(&["A /x.md"]), &Shas::new(), windows_path_ok).local, prev);
        // 形の合わない記録（手で書き換えた、など）は使わずに決め直す
        let odd = names(&[("A /x.md", "elsewhere.md")]);
        assert_eq!(Names::settle(&odd, &Shas::new(), &shas(&["A /x.md"]), windows_path_ok).local, prev);
    }

    #[test]
    fn scans_are_read_back_as_github_paths() {
        let map = names(&[("A /x.md", "A/x.md")]);
        let seen = |s: &str| Seen { sha: s.into(), size: 1, mtime: None };
        let raw: BTreeMap<String, Seen> = [("A/x.md".to_string(), seen("1")), ("b.md".to_string(), seen("2"))].into();
        let got: Vec<String> = to_github(raw, &map).into_keys().collect();
        assert_eq!(got, ["A /x.md", "b.md"]);
    }
}
