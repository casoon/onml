//! ONML lists. Links only order siblings. Containment has a separate traversal.
use crate::{Diagnostic, Document, ErrorCode as Code, MAX_INPUT_BYTES, Pos, parse_work};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub const MAX_ENTRIES: usize = 4096;
pub const MAX_LIST_DEPTH: usize = 16;
pub const MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;

#[derive(Debug, PartialEq)]
pub enum Work {
    Book(Box<Document>),
    List(List),
}
#[derive(Debug, PartialEq)]
pub struct List {
    pub title: String,
    pub entries: Vec<Entry>,
}
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub target: Target,
    pub pos: Pos,
}
#[derive(Debug, PartialEq)]
pub enum Target {
    File(String),
    Inline(Work),
}

pub(crate) fn valid_path(path: &str) -> bool {
    path.split('/').all(|c| !c.is_empty())
        && !path.ends_with("/.onml")
        && path != ".onml"
        && path.ends_with(".onml")
        && !path.contains(['\\', ':', '?', '#', '%'])
        && !path.chars().any(char::is_control)
}
impl Entry {
    fn error(&self, code: Code, attr: Option<&'static str>) -> Diagnostic {
        Diagnostic {
            element: Some("item"),
            attribute: attr,
            element_id: Some(self.id.clone()),
            ..Diagnostic::new(code, self.pos)
        }
    }
}
impl List {
    pub(crate) fn from_links(
        title: String,
        links: Vec<(Entry, Option<String>)>,
        pos: Pos,
    ) -> Result<Self, Diagnostic> {
        if links.is_empty() {
            return Err(Diagnostic::new(Code::EmptyContent, pos));
        }
        let mut index = HashMap::new();
        for (i, (item, _)) in links.iter().enumerate() {
            if index.insert(item.id.as_str(), i).is_some() {
                return Err(item.error(Code::DuplicateId, Some("id")));
            }
        }
        let mut incoming = vec![false; links.len()];
        let mut successors = Vec::with_capacity(links.len());
        for (item, next) in &links {
            let target = if let Some(id) = next {
                let &j = index
                    .get(id.as_str())
                    .ok_or_else(|| item.error(Code::UnknownNext, Some("next")))?;
                if std::mem::replace(&mut incoming[j], true) {
                    return Err(item.error(Code::MultiplePrevious, Some("next")));
                }
                Some(j)
            } else {
                None
            };
            successors.push(target);
        }
        let mut starts = incoming
            .iter()
            .enumerate()
            .filter(|(_, seen)| !**seen)
            .map(|(i, _)| i);
        let mut current = starts.next();
        if let Some(i) = starts.next() {
            return Err(links[i].0.error(Code::Disconnected, None));
        }
        let mut ranks = vec![usize::MAX; links.len()];
        let mut rank = 0;
        // With at most one incoming edge, no chain starting at a head can enter a loop.
        while let Some(i) = current {
            ranks[i] = rank;
            rank += 1;
            current = successors[i];
        }
        if let Some(i) = ranks.iter().position(|&n| n == usize::MAX) {
            return Err(links[i].0.error(Code::OrderCycle, Some("next")));
        }
        let mut keyed: Vec<_> = ranks
            .into_iter()
            .zip(links.into_iter().map(|(e, _)| e))
            .collect();
        keyed.sort_unstable_by_key(|(rank, _)| *rank);
        Ok(Self {
            title,
            entries: keyed.into_iter().map(|(_, e)| e).collect(),
        })
    }
}

impl Work {
    /// Emit canonical XML. The current vector order defines all next links.
    pub fn to_xml(&self) -> String {
        if let Self::Book(doc) = self {
            return crate::write(doc);
        }
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        self.emit(0, &mut out);
        out
    }
    fn emit(&self, depth: usize, out: &mut String) {
        let pad = "  ".repeat(depth);
        match self {
            Self::Book(doc) => {
                out.push_str(&crate::write::write_book(doc, depth));
            }
            Self::List(list) => {
                out.push_str(&format!(
                    "{pad}<list xmlns=\"{}\" version=\"{}\" title=\"",
                    crate::NAMESPACE,
                    crate::CURRENT_VERSION.as_string()
                ));
                crate::write::escape_attr(&list.title, out);
                out.push_str("\">\n");
                for (i, entry) in list.entries.iter().enumerate() {
                    out.push_str(&format!("{pad}  <item id=\""));
                    crate::write::escape_attr(&entry.id, out);
                    out.push('"');
                    if let Some(next) = list.entries.get(i + 1) {
                        out.push_str(" next=\"");
                        crate::write::escape_attr(&next.id, out);
                        out.push('"');
                    }
                    match &entry.target {
                        Target::File(path) => {
                            out.push_str(" href=\"");
                            crate::write::escape_attr(path, out);
                            out.push_str("\"/>\n");
                        }
                        Target::Inline(work) => {
                            out.push_str(">\n");
                            work.emit(depth + 2, out);
                            out.push_str(&format!("{pad}  </item>\n"));
                        }
                    }
                }
                out.push_str(&format!("{pad}</list>\n"));
            }
        }
    }
}

/// Diagnostic plus stable item IDs from the root to the failing reference.
#[derive(Debug)]
pub struct Problem {
    pub path: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
}
struct Resolver {
    root: PathBuf,
    active: HashSet<PathBuf>,
    remaining: usize,
    count: usize,
    path: Vec<String>,
}
impl Resolver {
    fn fail(&self, diagnostics: Vec<Diagnostic>) -> Problem {
        Problem {
            path: self.path.clone(),
            diagnostics,
        }
    }
    fn load(&mut self, path: &Path, via: Option<&Entry>, depth: usize) -> Result<Work, Problem> {
        let err = |code| {
            self.fail(vec![via.map_or_else(
                || Diagnostic::new(code, Pos::default()),
                |e| e.error(code, Some("href")),
            )])
        };
        let path = path
            .canonicalize()
            .map_err(|_| err(Code::FileUnavailable))?;
        if !path.starts_with(&self.root) {
            return Err(err(Code::InvalidPath));
        }
        if self.active.contains(&path) {
            return Err(err(Code::FileCycle));
        }
        if !path.is_file() {
            return Err(err(Code::FileUnavailable));
        }
        let mut buf = Vec::new();
        let limit = self.remaining.min(MAX_INPUT_BYTES);
        File::open(&path)
            .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut buf))
            .map_err(|_| err(Code::FileUnavailable))?;
        if buf.len() > limit {
            return Err(err(Code::ListLimit));
        }
        self.remaining -= buf.len();
        let mut work = parse_work(&buf).map_err(|d| self.fail(d))?;
        self.active.insert(path.clone());
        self.expand(&mut work, path.parent().unwrap(), depth)?;
        self.active.remove(&path);
        Ok(work)
    }
    // Check resources only during explicit project resolution. Rebase for bundle.
    fn figures(&self, blocks: &mut [crate::Block], base: &Path) -> Result<(), Problem> {
        for block in blocks {
            match block {
                crate::Block::Scene(s) => self.figures(&mut s.blocks, base)?,
                crate::Block::Figure(f) => {
                    let err = |code| {
                        self.fail(vec![Diagnostic {
                            element: Some("figure"),
                            element_id: Some(f.id.clone()),
                            attribute: Some("href"),
                            ..Diagnostic::new(code, f.pos)
                        }])
                    };
                    let file = base.join(&f.href);
                    let target = file
                        .canonicalize()
                        .map_err(|_| err(Code::FileUnavailable))?;
                    if !target.starts_with(&self.root) {
                        return Err(err(Code::InvalidPath));
                    }
                    if !target.is_file() {
                        return Err(err(Code::FileUnavailable));
                    }
                    f.href = file
                        .strip_prefix(&self.root)
                        .unwrap()
                        .to_str()
                        .ok_or_else(|| err(Code::InvalidPath))?
                        .replace(std::path::MAIN_SEPARATOR, "/");
                }
                _ => {}
            }
        }
        Ok(())
    }
    fn expand(&mut self, work: &mut Work, base: &Path, depth: usize) -> Result<(), Problem> {
        let list = match work {
            Work::Book(book) => {
                for chapter in &mut book.chapters {
                    self.figures(&mut chapter.blocks, base)?;
                }
                return Ok(());
            }
            Work::List(list) => list,
        };
        self.count += list.entries.len();
        if depth >= MAX_LIST_DEPTH || self.count > MAX_ENTRIES {
            return Err(self.fail(vec![Diagnostic::new(Code::ListLimit, Pos::default())]));
        }
        for entry in &mut list.entries {
            self.path.push(entry.id.clone());
            match &mut entry.target {
                Target::Inline(sub) => self.expand(sub, base, depth + 1)?,
                Target::File(href) => {
                    let file = base.join(href);
                    entry.target = Target::Inline(self.load(&file, Some(entry), depth + 1)?);
                }
            }
            self.path.pop();
        }
        Ok(())
    }
}
/// Explicit, local-only resolution. The entry file's directory is the project boundary.
pub fn resolve(path: &Path) -> Result<Work, Problem> {
    let path = path.canonicalize().map_err(|_| Problem {
        path: vec![],
        diagnostics: vec![Diagnostic::new(Code::FileUnavailable, Pos::default())],
    })?;
    let mut resolver = Resolver {
        root: path.parent().unwrap_or(&path).to_owned(),
        active: HashSet::new(),
        remaining: MAX_TOTAL_BYTES,
        count: 0,
        path: vec![],
    };
    resolver.load(&path, None, 0)
}
