// rootlore sync init --progress-json の進み具合。デスクトップアプリが標準出力を1行ずつ読み、取り込み中の画面に出す
// （desktop/src-tauri/src/obsidian_sync.rs の run_cli）。既定では何も出さない。
// 数えるのは、手元か GitHub に書く必要のあるファイル（取り込む・送る・まとめる・消す・移す）。両方で同じで記録だけのものは数えない。
// 送る間に GitHub が先に変わって計画し直したときは、その周回の数を total に足す（done は減らない）。

use serde_json::json;

pub type Sink = Box<dyn FnMut(usize, usize) + Send>;

#[derive(Default)]
pub struct Progress {
    done: usize,
    total: usize,
    sink: Option<Sink>,
}

impl Progress {
    /// 1行に1つ、{"progress":{"done":N,"total":M}} を標準出力に書く
    pub fn json_lines() -> Self {
        Self::to(Box::new(|done, total| println!("{}", line(done, total))))
    }

    pub fn to(sink: Sink) -> Self {
        Progress { done: 0, total: 0, sink: Some(sink) }
    }

    /// 周回で書くファイルの数を足す。返すのは、その周回が終わったときの done
    pub fn plan(&mut self, count: usize) -> usize {
        self.total += count;
        if count > 0 {
            self.emit();
        }
        self.done + count
    }

    pub fn step(&mut self, count: usize) {
        self.reach(self.done + count);
    }

    /// done を at まで進める（total を超えない。戻さない）
    pub fn reach(&mut self, at: usize) {
        let at = at.min(self.total);
        if at > self.done {
            self.done = at;
            self.emit();
        }
    }

    fn emit(&mut self) {
        if let Some(sink) = &mut self.sink {
            sink(self.done, self.total);
        }
    }
}

pub fn line(done: usize, total: usize) -> String {
    json!({ "progress": { "done": done, "total": total } }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn done_never_goes_back_or_past_the_total() {
        let seen = Arc::new(Mutex::new(vec![]));
        let s = seen.clone();
        let mut p = Progress::to(Box::new(move |d, t| s.lock().unwrap().push((d, t))));
        assert_eq!(p.plan(0), 0);
        let end = p.plan(5);
        p.step(2);
        p.step(10);
        p.reach(1);
        p.reach(end);
        assert_eq!(*seen.lock().unwrap(), [(0, 5), (2, 5), (5, 5)]);
        assert_eq!(line(3, 7), r#"{"progress":{"done":3,"total":7}}"#);
    }
}
