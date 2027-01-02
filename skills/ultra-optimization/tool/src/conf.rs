//! race.toml を読む。TOML のうち、このツールで使う書き方だけ：表の並び（[[entry]] と [[case]]）、文字列、数、true と false、配列

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
    Yes(bool),
    List(Vec<Value>),
}
pub type Table = Vec<(String, Value)>;

#[derive(Clone)]
pub struct Entry {
    pub name: String,
    pub cmd: Vec<String>,
    pub broken: bool,
    /// `{in}` を `{packed}` に詰めるコマンド。あれば、`cmd` は `{packed}` から答えに戻す
    pub pack: Option<Vec<String>>,
    /// 重さを量るファイルとフォルダ（実行ファイル、アプリ、戻すプログラムなど）
    pub weigh: Vec<String>,
    /// 量り終えた重さ。作り直すと消えるものは、先に量っておく
    pub weight: Option<u64>,
}
impl Entry {
    fn says(&self, mark: &str) -> bool {
        self.cmd.iter().chain(self.pack.iter().flatten()).any(|part| part.contains(mark))
    }
    /// コマンドと、量るものの場所を、まとめて書きかえる
    pub fn map(&self, change: impl Fn(&[String]) -> Vec<String>) -> Entry {
        Entry { cmd: change(&self.cmd), pack: self.pack.as_ref().map(|pack| change(pack)), weigh: change(&self.weigh), ..self.clone() }
    }
    /// 前の結果を使い回す候補か
    pub fn reuses(&self) -> bool {
        self.says("{cache}")
    }
    /// 答えをファイルに書く候補か
    pub fn writes(&self) -> bool {
        self.cmd.iter().any(|part| part.contains("{out}"))
    }
    /// スレッドの数を変えられる候補か
    pub fn spreads(&self) -> bool {
        self.says("{threads}")
    }
}
#[derive(Clone)]
pub struct Case {
    pub name: String,
    pub input: Option<PathBuf>,
    pub want: Option<PathBuf>,
    pub time: bool,
}
/// 答えが守るべき性質。`cmd` は、終了コード 0 で合格、1 で失格
#[derive(Clone)]
pub struct Law {
    pub name: String,
    pub cmd: Vec<String>,
    /// 最後の行に出た数字の上限
    pub max: Option<f64>,
}
/// 総当たりする設定。`cmd` と `build` の `{名前}` に、値が 1 つずつ入る。1 つ目が今の値
#[derive(Clone)]
pub struct Knob {
    pub name: String,
    pub values: Vec<String>,
}
#[derive(Clone)]
pub struct Conf {
    pub knobs: Vec<Knob>,
    /// 設定を変えるたびに走らせる、ビルドのコマンド
    pub build: Option<Vec<String>>,
    /// `ultra next` が候補のフォルダへ写すファイルとフォルダ
    pub source: Vec<String>,
    /// 偽なら、参照実装とのバイトの比較をせず、`laws` だけで決める
    pub compare: bool,
    pub laws: Vec<Law>,
    pub base: PathBuf,
    pub rounds: usize,
    pub min_gain: f64,
    /// 真なら、速さではなく小ささで 1 位を決める（goal = "size"）
    pub smallest: bool,
    pub entries: Vec<Entry>,
    pub cases: Vec<Case>,
}

struct Reader<'a> {
    rest: std::iter::Peekable<std::str::Chars<'a>>,
    line: usize,
}

impl Reader<'_> {
    fn next(&mut self) -> Option<char> {
        let c = self.rest.next();
        self.line += usize::from(c == Some('\n'));
        c
    }
    fn skips(&mut self, c: char) -> bool {
        let hit = self.rest.peek() == Some(&c);
        if hit {
            self.next();
        }
        hit
    }
    fn blank(&mut self) {
        while self.rest.next_if(|c| matches!(c, ' ' | '\t' | '\r')).is_some() {}
    }
    /// 空白と、改行と、# から行の終わりまで
    fn gap(&mut self) {
        loop {
            self.blank();
            if self.rest.peek() == Some(&'#') {
                while self.rest.next_if(|&c| c != '\n').is_some() {}
            }
            if !self.skips('\n') {
                return;
            }
        }
    }
    fn word(&mut self, also: &str) -> String {
        std::iter::from_fn(|| self.rest.next_if(|&c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || also.contains(c))).collect()
    }
    fn key(&mut self) -> Result<String, String> {
        if matches!(self.rest.peek(), Some('"' | '\'')) {
            return self.text();
        }
        let word = self.word("");
        if word.is_empty() { Err("a name is missing".into()) } else { Ok(word) }
    }

    fn text(&mut self) -> Result<String, String> {
        let quote = self.next().unwrap_or('"');
        let mut out = String::new();
        loop {
            match self.next() {
                None | Some('\n') => return Err("the string is not closed".into()),
                Some(c) if c == quote => break,
                Some('\\') if quote == '"' => out.push(match self.next() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('r') => '\r',
                    Some('b') => '\u{8}',
                    Some('f') => '\u{c}',
                    Some(c @ ('"' | '\\')) => c,
                    Some(c @ ('u' | 'U')) => {
                        let digits: String = (0..if c == 'u' { 4 } else { 8 }).filter_map(|_| self.next()).collect();
                        let found = u32::from_str_radix(&digits, 16).ok().and_then(char::from_u32);
                        found.ok_or(format!("no such character: \\{c}{digits}"))?
                    }
                    _ => return Err("wrong character after \\. In Windows paths, write / or \\\\".into()),
                }),
                Some(c) => out.push(c),
            }
        }
        if out.is_empty() && self.rest.peek() == Some(&quote) {
            return Err("triple quotes are not supported".into());
        }
        Ok(out)
    }

    fn value(&mut self) -> Result<Value, String> {
        match self.rest.peek() {
            Some('"' | '\'') => Ok(Value::Text(self.text()?)),
            Some('[') => {
                self.next();
                let mut list = vec![];
                loop {
                    self.gap();
                    if self.skips(']') {
                        return Ok(Value::List(list));
                    }
                    list.push(self.value()?);
                    self.gap();
                    if !self.skips(',') && self.rest.peek() != Some(&']') {
                        return Err("a comma is missing in the array".into());
                    }
                }
            }
            _ => match self.word(".+").as_str() {
                "true" => Ok(Value::Yes(true)),
                "false" => Ok(Value::Yes(false)),
                word if word.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') => {
                    word.replace('_', "").parse().map(Value::Number).map_err(|_| format!("cannot read the value {word}"))
                }
                word => Err(format!("cannot read the value {word} (put strings in \")")),
            },
        }
    }
}

/// 使える表の名前を `kinds` に渡すと、`[いちばん上の設定（1 つだけ）, 1 つ目の表の並び, 2 つ目の表の並び, …]` を返す
pub fn parse(text: &str, kinds: &[&str]) -> Result<Vec<Vec<Table>>, String> {
    let mut from = Reader { rest: text.trim_start_matches('\u{feff}').chars().peekable(), line: 1 };
    let mut all = vec![vec![]; kinds.len() + 1];
    all[0].push(vec![]);
    let mut now = 0;
    loop {
        from.gap();
        let line = from.line;
        let wrong = |what: String| format!("line {line}: {what}");
        if from.rest.peek().is_none() {
            return Ok(all);
        }
        if from.skips('[') {
            let double = from.skips('[');
            from.blank();
            let name = from.key().map_err(wrong)?;
            from.blank();
            let usable = || kinds.iter().map(|k| format!("[[{k}]]")).collect::<Vec<_>>().join(" and ");
            now = 1 + kinds.iter().position(|k| *k == name).ok_or_else(|| wrong(format!("unknown table {name} (known: {})", usable())))?;
            if !(double && from.skips(']') && from.skips(']')) {
                return Err(wrong(format!("write [[{name}]]")));
            }
            all[now].push(vec![]);
        } else {
            let key = from.key().map_err(wrong)?;
            from.blank();
            if !from.skips('=') {
                return Err(wrong(format!("= is missing after {key}")));
            }
            from.blank();
            let value = from.value().map_err(wrong)?;
            let table = all[now].last_mut().expect("表は、見出しで足してある");
            if table.iter().any(|(old, _)| *old == key) {
                return Err(wrong(format!("{key} is there twice")));
            }
            table.push((key, value));
        }
        from.blank();
        if !matches!(from.rest.peek(), None | Some('\n' | '#')) {
            return Err(wrong("unexpected characters at the end of the line".into()));
        }
    }
}

pub fn get<'a>(table: &'a Table, key: &str) -> Option<&'a Value> {
    table.iter().find(|(name, _)| name == key).map(|(_, value)| value)
}
fn text(table: &Table, key: &str) -> Result<Option<String>, String> {
    match get(table, key) {
        None => Ok(None),
        Some(Value::Text(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{key} must be a string")),
    }
}
fn number(table: &Table, key: &str, or: f64) -> Result<f64, String> {
    match get(table, key) {
        None => Ok(or),
        Some(Value::Number(n)) => Ok(*n),
        Some(_) => Err(format!("{key} must be a number")),
    }
}
fn yes(table: &Table, key: &str, or: bool) -> Result<bool, String> {
    match get(table, key) {
        None => Ok(or),
        Some(Value::Yes(yes)) => Ok(*yes),
        Some(_) => Err(format!("{key} must be true or false")),
    }
}

/// 文字列の配列。`what` は、間違いを知らせるときの名前
pub fn list(value: &Value, what: &str) -> Result<Vec<String>, String> {
    let part = |part: &Value| if let Value::Text(part) = part { Some(part.clone()) } else { None };
    let parts = if let Value::List(parts) = value { parts.iter().map(part).collect() } else { None };
    parts.filter(|parts: &Vec<String>| !parts.is_empty()).ok_or(format!("{what} must be an array of strings"))
}

/// 名前の並び。抜けも重なりも許さない
pub fn names(kind: &str, tables: &[Table]) -> Result<Vec<String>, String> {
    let names: Vec<_> = tables.iter().map(|t| text(t, "name")).collect::<Result<_, _>>()?;
    if names.iter().enumerate().any(|(i, name)| name.is_none() || names[..i].contains(name)) {
        return Err(format!("every [[{kind}]] needs a name of its own"));
    }
    Ok(names.into_iter().flatten().collect())
}

/// 設定ファイルを読んで、`(ファイルのあるフォルダ, 表)` を返す
pub fn read(path: &Path, kinds: &[&str]) -> Result<(PathBuf, Vec<Vec<Table>>), String> {
    let unreadable = |e: String| format!("cannot read {} ({e})", path.display());
    let text = std::fs::read_to_string(path).map_err(|e| unreadable(e.to_string()))?;
    let all = parse(&text, kinds).map_err(unreadable)?;
    let base = std::path::absolute(path).map_err(|e| unreadable(e.to_string()))?;
    Ok((base.parent().unwrap_or(Path::new("/")).to_path_buf(), all))
}

impl Conf {
    /// 総当たりしないときは、どの設定も 1 つ目の値にする
    pub fn settle(&mut self) {
        let first: Vec<usize> = vec![0; self.knobs.len()];
        for i in 0..self.entries.len() {
            self.entries[i] = self.entries[i].map(|parts| self.fill(parts, &first));
        }
    }
    /// `{設定の名前}` を、`chosen` 番目の値に置き換える。`{dir}` は、候補のフォルダに替えてなければ、今のフォルダにする
    pub fn fill(&self, parts: &[String], chosen: &[usize]) -> Vec<String> {
        let fill = |part: &String| self.knobs.iter().zip(chosen).fold(part.replace("{dir}", "."), |part, (knob, &i)| part.replace(&format!("{{{}}}", knob.name), &knob.values[i]));
        parts.iter().map(fill).collect()
    }
}

pub fn load(path: &Path) -> Result<Conf, String> {
    let (base, all) = read(path, &["entry", "case", "law", "knob"])?;
    let [top, entries, cases, laws, knobs] = &all[..] else { unreachable!("表は 4 種類") };
    if entries.is_empty() || yes(&entries[0], "broken", false)? {
        return Err("the first [[entry]] must be the reference".into());
    }
    if cases.is_empty() {
        return Err("there is no [[case]]".into());
    }
    let (entry_names, case_names, law_names) = (names("entry", entries)?, names("case", cases)?, names("law", laws)?);
    let compare = yes(&top[0], "compare", true)?;
    if !compare && laws.is_empty() {
        return Err("compare = false needs at least one [[law]], or nothing checks the answers".into());
    }
    if !compare && !entries.iter().any(|t| matches!(get(t, "broken"), Some(Value::Yes(true)))) {
        return Err("compare = false needs an entry that is broken on purpose (broken = true), or nobody knows whether the laws catch anything".into());
    }

    let mut out = Conf { rounds: number(&top[0], "rounds", 11.0)? as usize, min_gain: number(&top[0], "min_gain", 1.03)?, smallest: false, compare, laws: vec![], knobs: vec![], build: None, source: vec![], base, entries: vec![], cases: vec![] };
    for (table, name) in entries.iter().zip(entry_names) {
        let cmd = list(get(table, "cmd").unwrap_or(&Value::Yes(false)), &format!("cmd of {name}"))?;
        let pack = get(table, "pack").map(|pack| list(pack, &format!("pack of {name}"))).transpose()?;
        let weigh = get(table, "weigh").map(|weigh| list(weigh, &format!("weigh of {name}"))).transpose()?.unwrap_or_default();
        let says = |parts: &[String], mark: &str| parts.iter().any(|part| part.contains(mark));
        match &pack {
            Some(pack) if !says(pack, "{in}") || !says(pack, "{packed}") => return Err(format!("pack of {name} needs {{in}} and {{packed}}")),
            Some(_) if !says(&cmd, "{packed}") => return Err(format!("{name} has pack, so its cmd has to read {{packed}}")),
            // 元の入力が見えたら、写すだけで正解になってしまう
            Some(_) if says(&cmd, "{in}") => return Err(format!("{name} has pack, so its cmd must not see {{in}}: it has to rebuild the answer from {{packed}} alone")),
            None if says(&cmd, "{packed}") => return Err(format!("cmd of {name} reads {{packed}}, but there is no pack to make it")),
            _ => {}
        }
        out.entries.push(Entry { broken: yes(table, "broken", false)?, name, cmd, pack, weigh, weight: None });
    }
    out.smallest = match text(&top[0], "goal")?.as_deref() {
        None | Some("speed") => false,
        Some("size") if !out.entries.iter().any(|e| !e.broken && (e.pack.is_some() || !e.weigh.is_empty())) => return Err("goal = \"size\" needs an entry with pack or weigh, or there is nothing to weigh".into()),
        Some("size") => true,
        Some(other) => return Err(format!("goal is \"speed\" or \"size\", not \"{other}\"")),
    };
    out.build = get(&top[0], "build").map(|build| list(build, "build")).transpose()?;
    out.source = get(&top[0], "source").map(|source| list(source, "source")).transpose()?.unwrap_or_default();
    for (table, name) in knobs.iter().zip(names("knob", knobs)?) {
        let values = list(get(table, "values").unwrap_or(&Value::Yes(false)), &format!("values of {name}"))?;
        if ["in", "out", "packed", "ref", "cache", "threads", "dir"].contains(&&*name) {
            return Err(format!("a knob cannot be called {name}, because {{{name}}} already means something else"));
        }
        if values.len() < 2 || values.iter().enumerate().any(|(i, value)| values[..i].contains(value)) {
            return Err(format!("values of {name} needs two or more different strings"));
        }
        let mark = format!("{{{name}}}");
        if !out.build.iter().chain(out.entries.iter().flat_map(|e| [Some(&e.cmd), e.pack.as_ref(), Some(&e.weigh)].into_iter().flatten())).flatten().any(|part| part.contains(&mark)) {
            return Err(format!("{mark} is in no cmd, pack or weigh, and not in build, so the knob changes nothing"));
        }
        out.knobs.push(Knob { name, values });
    }
    for (table, name) in laws.iter().zip(law_names) {
        let cmd = list(get(table, "cmd").unwrap_or(&Value::Yes(false)), &format!("cmd of {name}"))?;
        let max = get(table, "max").map(|_| number(table, "max", 0.0)).transpose()?;
        if max.is_some_and(|max| !max.is_finite()) {
            return Err(format!("max of {name} must be a finite number"));
        }
        out.laws.push(Law { name, cmd, max });
    }
    for (table, name) in cases.iter().zip(case_names) {
        let file = |key: &str| {
            let Some(short) = text(table, key)? else { return Ok(None) };
            let long = out.base.join(&short);
            if long.is_file() { Ok(Some(long)) } else { Err(format!("{key} of {name} not found: {short}")) }
        };
        let (input, want) = (file("in")?, file("want")?);
        out.cases.push(Case { input, want, time: yes(table, "time", true)?, name });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{Value, parse};

    #[test]
    fn values() {
        let text = "\u{feff}rounds = 1_1 # 回数\r\nmin_gain = 1.03\n'a b' = -2.5e1\n[[entry]]\nname = \"参照\\\"実装\\u3042\"\ncmd = [ # 途中の改行\n  \"./a\",\n  '{in}\\x', # 終わりの , も\n]\nbroken = true\n\n[[ entry ]]\n[[case]]\ntime=false";
        let [top, entries, cases] = parse(text, &["entry", "case"]).unwrap().try_into().unwrap();
        assert_eq!(top[0], [("rounds".into(), Value::Number(11.0)), ("min_gain".into(), Value::Number(1.03)), ("a b".into(), Value::Number(-25.0))]);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0][0].1, Value::Text("参照\"実装あ".into()));
        assert_eq!(entries[0][1].1, Value::List(vec![Value::Text("./a".into()), Value::Text("{in}\\x".into())]));
        assert_eq!(cases[0], [("time".into(), Value::Yes(false))]);
    }

    /// 間違いは、行の番号と一緒に知らせる。黙って読み飛ばさない
    #[test]
    fn mistakes() {
        for (text, line) in [
            ("rounds = ", 1),
            ("\nrounds 3", 2),
            ("a = 1\na = 2", 2),
            ("\n\n[entry]", 3),
            ("[[entri]]", 1),
            ("a = \"x", 1),
            ("a = \"C:\\work\"", 1),
            ("a = [1 2]", 1),
            ("a = 1 b = 2", 1),
            ("a = yes", 1),
            ("a = \"\"\"x\"\"\"", 1),
            ("a = 2026-12-25", 1),
        ] {
            let e = parse(text, &["entry", "case"]).expect_err(text);
            assert!(e.starts_with(&format!("line {line}: ")), "{text:?} -> {e}");
        }
    }
}
