//! Try candidates in a workspace and remember the answers.

use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::time::{Duration, Instant};

use crate::project::{Files, Workspace};
use crate::typescript::{Compiler, Diagnostic, Span, Verdict};

/// Called after every compiler run with the run count, the candidate and
/// whether it was accepted. Progress displays use it.
type Observer<'a> = Box<dyn FnMut(usize, &Files, bool) + 'a>;

pub struct Trials<'a> {
    compiler: &'a Compiler,
    workspace: &'a mut Workspace,
    target: &'a Diagnostic,
    /// Every error in the original. Any other error rejects a candidate.
    known: &'a [Diagnostic],
    deadline: Instant,
    answers: HashMap<u64, bool>,
    /// Compiler runs, without the candidates answered from memory.
    pub count: usize,
    /// Runs that timed out or crashed. Their candidates were rejected.
    pub inconclusive: usize,
    /// Set once a candidate was turned down only because time had run out.
    pub stopped_early: bool,
    /// Files whose code could not be reduced, with the reason.
    pub unparsed: BTreeMap<String, String>,
    observer: Option<Observer<'a>>,
}

impl<'a> Trials<'a> {
    pub fn new(
        compiler: &'a Compiler,
        workspace: &'a mut Workspace,
        target: &'a Diagnostic,
        known: &'a [Diagnostic],
        time_limit: Duration,
    ) -> Self {
        Self {
            compiler,
            workspace,
            target,
            known,
            deadline: Instant::now() + time_limit,
            answers: HashMap::new(),
            count: 0,
            inconclusive: 0,
            stopped_early: false,
            unparsed: BTreeMap::new(),
            observer: None,
        }
    }

    pub fn on_trial(mut self, observer: impl FnMut(usize, &Files, bool) + 'a) -> Self {
        self.observer = Some(Box::new(observer));
        self
    }

    pub fn out_of_time(&self) -> bool {
        Instant::now() >= self.deadline
    }

    /// Whether a candidate still shows the target error. When time is up the
    /// answer is always no, so the search ends with its best result so far.
    pub fn accept(&mut self, sources: &Files) -> io::Result<bool> {
        let mut hasher = DefaultHasher::new();
        sources.hash(&mut hasher);
        let key = hasher.finish();
        if let Some(answer) = self.answers.get(&key) {
            return Ok(*answer);
        }
        if self.out_of_time() {
            self.stopped_early = true;
            return Ok(false);
        }
        self.workspace.set_sources(sources)?;
        self.count += 1;
        let check = self.compiler.check(self.workspace.path())?;
        let answer = match check.judge(self.target, self.known) {
            Verdict::Match => true,
            Verdict::Mismatch => false,
            Verdict::Inconclusive(_) => {
                self.inconclusive += 1;
                false
            }
        };
        self.answers.insert(key, answer);
        if let Some(observer) = &mut self.observer {
            observer(self.count, sources, answer);
        }
        Ok(answer)
    }

    /// The removable code in one file. Empty if it cannot be parsed.
    pub fn outline(&mut self, sources: &Files, name: &str) -> io::Result<Vec<Span>> {
        self.workspace.set_sources(sources)?;
        match self.compiler.outline(self.workspace.path(), name)? {
            Ok(spans) => Ok(spans),
            Err(reason) => {
                self.unparsed.insert(name.to_owned(), reason);
                Ok(Vec::new())
            }
        }
    }
}
