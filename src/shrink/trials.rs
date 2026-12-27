//! Try candidates in several workspaces at once and remember the answers.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::thread;
use std::time::{Duration, Instant};

use super::code;
use super::hollow::{self, Values};
use super::worker::{Judged, Worker};
use crate::oracle::{Check, Failure, Focus, Oracle, Verdict};
use crate::outline::{Facts, Language, Outline};
use crate::project::{Files, PackageGraph, Workspace};
use crate::python;
use std::sync::Arc;

/// Called after every compiler run with the run count, the candidate and
/// whether it was accepted. Progress displays use it.
type Observer<'a> = Box<dyn FnMut(usize, &Files, bool) + 'a>;

/// Why files are reduced line by line in a project without TypeScript.
pub const NO_PARSER: &str = "the project has no TypeScript parser";

pub struct Trials<'a> {
    oracle: &'a Oracle,
    workers: Vec<Worker<'a>>,
    /// Reads Python files.
    python: Option<python::Server>,
    target: &'a Failure,
    /// Every failure in the original. For most kinds, any other failure
    /// rejects a candidate.
    known: &'a [Failure],
    focus: Focus,
    deadline: Instant,
    answers: HashMap<u64, bool>,
    /// Accepted by a server and not yet confirmed by `tsc`.
    provisional: HashSet<u64>,
    /// Candidates `tsc` accepted.
    confirmed: HashSet<u64>,
    /// Outlines by file name and text.
    outlines: HashMap<(String, u64), Outline>,
    /// Candidates the compiler judged, without those answered from memory.
    pub count: usize,
    /// Runs that timed out or crashed. Their candidates were rejected.
    pub inconclusive: usize,
    /// Set once a candidate was turned down only because time had run out.
    pub stopped_early: bool,
    /// Files reduced line by line because they could not be parsed, with
    /// the reason.
    pub line_by_line: BTreeMap<String, String>,
    /// Set if only the code can say why the failure appears.
    values: Option<Values>,
    observer: Option<Observer<'a>>,
}

impl<'a> Trials<'a> {
    /// Each workspace must already hold the packages. Candidates are tried
    /// in as many at once as there are workspaces.
    pub fn new(
        oracle: &'a Oracle,
        workspaces: Vec<Workspace>,
        (target, known): (&'a Failure, &'a [Failure]),
        focus: Focus,
        time_limit: Duration,
    ) -> Self {
        assert!(!workspaces.is_empty(), "trials need a workspace");
        Self {
            oracle,
            python: oracle
                .python
                .as_ref()
                .map(|python| python.server(oracle.compiler.limits)),
            focus,
            workers: workspaces
                .into_iter()
                .map(|workspace| Worker {
                    tests: None,
                    server: None,
                    workspace,
                })
                .collect(),
            target,
            known,
            deadline: Instant::now() + time_limit,
            answers: HashMap::new(),
            provisional: HashSet::new(),
            confirmed: HashSet::new(),
            outlines: HashMap::new(),
            count: 0,
            inconclusive: 0,
            stopped_early: false,
            line_by_line: BTreeMap::new(),
            values: None,
            observer: None,
        }
    }

    pub fn on_trial(mut self, observer: impl FnMut(usize, &Files, bool) + 'a) -> Self {
        self.observer = Some(Box::new(observer));
        self
    }

    /// Keep a compiler loaded in each workspace to outline files, and,
    /// where possible, something that checks candidates quickly: the
    /// compiler for TypeScript errors, the test runner for a failing test. A quick
    /// check is used only if it reports exactly what the real check
    /// reported for `original`. Returns whether it is used.
    ///
    /// The search then follows the quick answers, and `confirm` checks its
    /// results for real.
    pub fn start_servers(&mut self, original: &Files) -> io::Result<bool> {
        self.confirmed.insert(key(original));
        if self.oracle.is_quiet(Some(self.target)) {
            let facts = self.facts(original)?;
            let values = Values::of(facts.clone());
            self.values = Some(match self.oracle.wrong_field() {
                Some(path) => values.with_answer(path, &facts),
                None => values,
            });
        }
        let compiler = &self.oracle.compiler;
        for worker in &mut self.workers {
            if compiler.has_parser() {
                worker.server = Some(compiler.server(worker.workspace.path()));
            }
            worker.tests = self.oracle.test_server(worker.workspace.path());
        }
        let first = &mut self.workers[0];
        first.workspace.set_sources(original)?;
        // The second answer shows whether one run changes the next.
        let mut agrees = true;
        for _ in 0..2 {
            agrees = agrees
                && matches!(
                    first.quick_check(self.oracle)?,
                    Some(Check::Report(found)) if found == self.known
                );
        }
        if !agrees {
            self.stop_server_checks();
        }
        Ok(agrees)
    }

    /// From now on, each candidate's manifests decide which installed
    /// packages its copy shows.
    pub fn use_packages(&mut self, packages: &Arc<PackageGraph>) -> io::Result<()> {
        // A loaded test runner would keep the packages it already read.
        for tests in self.workers.iter_mut().filter_map(|w| w.tests.as_mut()) {
            tests.stop_checking();
        }
        for worker in &mut self.workers {
            worker.workspace.use_packages(packages.clone())?;
        }
        Ok(())
    }

    /// How many candidates are tried at once.
    pub fn width(&self) -> usize {
        self.workers.len()
    }

    /// Files whose imports lead to everything the failure needs.
    pub fn roots(&self) -> &[String] {
        &self.focus.roots
    }

    /// The file the rest of the code may be moved into.
    pub fn merge_into(&self) -> Option<&str> {
        self.focus.merge_into.as_deref()
    }

    pub fn out_of_time(&self) -> bool {
        Instant::now() >= self.deadline
    }

    /// Whether a candidate still shows the target error. When time is up the
    /// answer is always no, so the search ends with its best result so far.
    pub fn accept(&mut self, sources: &Files) -> io::Result<bool> {
        Ok(self
            .first_accepted(std::slice::from_ref(sources))?
            .is_some())
    }

    /// The position of the first candidate that still shows the target error.
    /// Candidates are tried side by side, but the answer is the one trying
    /// them in order would give.
    pub fn first_accepted(&mut self, candidates: &[Files]) -> io::Result<Option<usize>> {
        let keys: Vec<u64> = candidates.iter().map(key).collect();
        let mut pending: Vec<usize> = Vec::new();
        let mut remembered = None;
        if let Some(values) = self.values.take() {
            for (key, candidate) in keys.iter().zip(candidates) {
                if !self.answers.contains_key(key) && values.missing_in(&self.facts(candidate)?) {
                    self.answers.insert(*key, false);
                }
            }
            self.values = Some(values);
        }
        for (i, key) in keys.iter().enumerate() {
            match self.answers.get(key) {
                Some(true) if pending.is_empty() => return Ok(Some(i)),
                Some(true) => {
                    remembered = Some(i);
                    break;
                }
                Some(false) => {}
                None if pending.iter().any(|&p| keys[p] == *key) => {}
                None => pending.push(i),
            }
        }
        for group in pending.chunks(self.workers.len()) {
            if self.out_of_time() {
                self.stopped_early = true;
                break;
            }
            let found = self.judge_all(group.iter().map(|&i| &candidates[i]).collect())?;
            for (&i, judged) in group.iter().zip(found) {
                self.record(keys[i], &candidates[i], &judged);
            }
            if let Some(&i) = group.iter().find(|&&i| self.answers[&keys[i]]) {
                return Ok(Some(i));
            }
        }
        Ok(remembered)
    }

    /// Check a result with `tsc` if a server's answer led to it. If `tsc`
    /// disagrees, the servers stop checking, their answers are forgotten and
    /// the caller must go back to a result confirmed before.
    pub fn confirm(&mut self, sources: &Files) -> io::Result<bool> {
        let key = key(sources);
        if self.provisional.is_empty() || self.confirmed.contains(&key) {
            return Ok(true);
        }
        let worker = &mut self.workers[0];
        worker.workspace.set_sources(sources)?;
        self.count += 1;
        let check = self.oracle.check(worker.workspace.path())?;
        let verdict = self.oracle.judge(&check, self.target, self.known);
        let accepted = matches!(verdict, Verdict::Match);
        if accepted {
            self.confirmed.insert(key);
        } else {
            self.stop_server_checks();
            for unconfirmed in self.provisional.drain() {
                self.answers.remove(&unconfirmed);
            }
            self.answers.insert(key, false);
        }
        Ok(accepted)
    }

    /// What the code in `files` sets, reads, returns and passes.
    fn facts(&mut self, files: &Files) -> io::Result<Facts> {
        let mut facts = hollow::facts(files);
        for name in files.keys() {
            if Language::of(name) == Some(Language::Python) {
                facts.add(self.outline(files, name)?.facts);
            }
        }
        Ok(facts)
    }

    /// One file from several Python files, or `None` if they need to stay
    /// apart.
    pub fn merge_python(&mut self, parts: &[python::Part]) -> io::Result<Option<String>> {
        match &mut self.python {
            Some(server) => server.merge(parts),
            None => Ok(None),
        }
    }

    /// The pieces of one file. Without a parser, or if the file cannot be
    /// parsed, each line is a piece.
    pub fn outline(&mut self, sources: &Files, name: &str) -> io::Result<Outline> {
        let id = (name.to_owned(), hash(&sources[name]));
        if let Some(outline) = self.outlines.get(&id) {
            return Ok(outline.clone());
        }
        // Pages and styles are always taken line by line.
        if !code::is_code(name) {
            let outline = Outline::lines(&sources[name]);
            self.outlines.insert(id, outline.clone());
            return Ok(outline);
        }
        if Language::of(name) == Some(Language::Python) {
            let parsed = match &mut self.python {
                Some(server) => server.outline(&sources[name])?,
                None => Err("the command does not run Python".to_owned()),
            };
            let outline = parsed.unwrap_or_else(|reason| {
                self.line_by_line.insert(name.to_owned(), reason);
                python::outline_lines(&sources[name])
            });
            self.outlines.insert(id, outline.clone());
            return Ok(outline);
        }
        let compiler = &self.oracle.compiler;
        let parsed = if compiler.has_parser() {
            let worker = &mut self.workers[0];
            worker.workspace.set_sources(sources)?;
            let served = match &mut worker.server {
                Some(server) => server.outline(name)?,
                None => Err(String::new()),
            };
            match served {
                Ok(outline) => Ok(outline),
                Err(_) => compiler.outline(worker.workspace.path(), name)?,
            }
        } else {
            Err(NO_PARSER.to_owned())
        };
        let outline = parsed.unwrap_or_else(|reason| {
            self.line_by_line.insert(name.to_owned(), reason);
            Outline::lines(&sources[name])
        });
        self.outlines.insert(id, outline.clone());
        Ok(outline)
    }

    /// One candidate per worker, each in its own thread.
    fn judge_all(&mut self, candidates: Vec<&Files>) -> io::Result<Vec<Judged>> {
        let (oracle, target, known) = (self.oracle, self.target, self.known);
        if let [only] = candidates[..] {
            return Ok(vec![self.workers[0].judge(oracle, only, target, known)?]);
        }
        thread::scope(|scope| {
            let running: Vec<_> = self
                .workers
                .iter_mut()
                .zip(candidates)
                .map(|(worker, sources)| {
                    scope.spawn(move || worker.judge(oracle, sources, target, known))
                })
                .collect();
            running
                .into_iter()
                .map(|thread| thread.join().expect("a trial panicked"))
                .collect()
        })
    }

    fn record(&mut self, key: u64, sources: &Files, judged: &Judged) {
        self.count += 1;
        self.inconclusive += usize::from(judged.inconclusive);
        if judged.accepted && judged.provisional {
            self.provisional.insert(key);
        }
        self.answers.insert(key, judged.accepted);
        if let Some(observer) = &mut self.observer {
            observer(self.count, sources, judged.accepted);
        }
    }

    fn stop_server_checks(&mut self) {
        for worker in &mut self.workers {
            if let Some(server) = &mut worker.server {
                server.stop_checking();
            }
            if let Some(tests) = &mut worker.tests {
                tests.stop_checking();
            }
        }
    }
}

fn key(sources: &Files) -> u64 {
    hash(sources)
}

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
