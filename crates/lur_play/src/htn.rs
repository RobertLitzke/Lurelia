//! A small hierarchical task planner (HTN), shared by the animals' pack
//! hunts (creatures/pack.rs) and the arena's squads (brain/squad.rs).
//!
//! A domain is a tree of static tables. A compound task (`Task::Any`) is a
//! list of methods, best first, each with a condition and the tasks that
//! carry it out; a primitive one (`Task::Do`) is a step somebody can be told
//! to do, with what must hold for it, what it will have changed once it is
//! done, and how to tell that it is. Planning goes down the tree over a copy
//! of the state, applying each step's effect, and backs up to the next
//! method when a later step cannot be done.
//!
//! What a domain's state holds and what its steps mean are the caller's: the
//! planner only picks the sequence. `Runner` keeps a plan going. It moves on
//! as steps are done, plans again when a step can no longer be done, and
//! changes its mind early only for a method that comes before the one it is
//! on, so a pack doesn't dither between two plans that are about as good.

/// One thing to do.
pub struct Step<S: 'static, A: 'static> {
    pub act: A,
    /// What must hold to do it, and to go on doing it.
    pub when: fn(&S) -> bool,
    /// What it will have changed, for planning the steps after it.
    pub then: fn(&mut S),
    /// Whether it is done. One that already is gets left out of a plan.
    pub done: fn(&S) -> bool,
}

/// One way to carry out a compound task.
pub struct Method<S: 'static, A: 'static> {
    pub name: &'static str,
    pub when: fn(&S) -> bool,
    pub tasks: &'static [Task<S, A>],
}

pub enum Task<S: 'static, A: 'static> {
    Do(Step<S, A>),
    Any(&'static [Method<S, A>]),
}

/// The most tasks one plan may open: a domain that calls itself without
/// getting anywhere fails rather than hangs.
const MOST_TASKS: u32 = 256;

/// The steps to take, in order, and the methods that led to them.
pub struct Plan<S: 'static, A: 'static> {
    pub steps: Vec<&'static Step<S, A>>,
    /// The method taken at each compound task, by its place in the list:
    /// compared as a whole, the smaller of two plans is the better.
    way: Vec<u8>,
    pub names: Vec<&'static str>,
}

/// Plan `root` from `state`. None when nothing in it can be done, or when
/// all of it is done already.
pub fn plan<S: Clone, A>(root: &'static Task<S, A>, state: &S) -> Option<Plan<S, A>> {
    let mut p = Plan { steps: Vec::new(), way: Vec::new(), names: Vec::new() };
    let mut left = MOST_TASKS;
    seek(&mut vec![root], state.clone(), &mut p, &mut left).then_some(p)
}

/// Carry out `todo`, last first, from state `s`, adding to `p`. Leaves `p` as
/// it was when it can't.
fn seek<S: Clone, A>(todo: &mut Vec<&'static Task<S, A>>, mut s: S, p: &mut Plan<S, A>, left: &mut u32) -> bool {
    if *left == 0 {
        return false;
    }
    *left -= 1;
    let Some(task) = todo.pop() else { return !p.steps.is_empty() };
    match task {
        Task::Do(step) => {
            if (step.done)(&s) {
                return seek(todo, s, p, left);
            }
            if !(step.when)(&s) {
                return false;
            }
            (step.then)(&mut s);
            p.steps.push(step);
            if seek(todo, s, p, left) {
                return true;
            }
            p.steps.pop();
            false
        }
        Task::Any(methods) => {
            for (i, m) in methods.iter().enumerate() {
                if !(m.when)(&s) {
                    continue;
                }
                let kept = (p.steps.len(), p.way.len(), p.names.len());
                p.way.push(i as u8);
                p.names.push(m.name);
                let mut next = todo.clone();
                next.extend(m.tasks.iter().rev());
                if seek(&mut next, s.clone(), p, left) {
                    return true;
                }
                p.steps.truncate(kept.0);
                p.way.truncate(kept.1);
                p.names.truncate(kept.2);
            }
            false
        }
    }
}

/// A plan being carried out.
pub struct Runner<S: 'static, A: 'static> {
    plan: Option<Plan<S, A>>,
    at: usize,
    /// Plans taken up, for the logs and the benches.
    pub plans: u32,
}

impl<S: 'static, A: 'static> Default for Runner<S, A> {
    fn default() -> Self {
        Runner { plan: None, at: 0, plans: 0 }
    }
}

impl<S: Clone, A: Copy> Runner<S, A> {
    /// What to do now, given how things stand. True beside it when this is
    /// a plan it has just taken up.
    pub fn tick(&mut self, root: &'static Task<S, A>, s: &S) -> Option<(A, bool)> {
        while self.step().is_some_and(|d| (d.done)(s)) {
            self.at += 1;
        }
        let going = self.step().is_some_and(|d| (d.when)(s));
        let fresh = plan(root, s);
        let better = match (&fresh, &self.plan) {
            (Some(f), Some(p)) if going => f.way < p.way,
            _ => !going,
        };
        let mut new = false;
        if better {
            new = fresh.is_some();
            self.plans += new as u32;
            self.plan = fresh;
            self.at = 0;
        }
        self.step().map(|d| (d.act, new))
    }

    fn step(&self) -> Option<&'static Step<S, A>> {
        self.plan.as_ref()?.steps.get(self.at).copied()
    }

    /// The methods the plan came by, outermost first.
    pub fn names(&self) -> &[&'static str] {
        self.plan.as_ref().map_or(&[], |p| &p.names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Default)]
    struct S {
        key: bool,
        open: bool,
        inside: bool,
        window: bool,
        /// A key is in reach.
        spare: bool,
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Do {
        Fetch,
        Unlock,
        Enter,
        Climb,
    }

    static HOUSE: Task<S, Do> = Task::Any(&[
        Method {
            name: "door",
            when: |_| true,
            tasks: &[
                Task::Any(&[
                    Method { name: "has key", when: |s| s.key, tasks: &[Task::Do(Step { act: Do::Unlock, when: |s| s.key, then: |s| s.open = true, done: |s| s.open })] },
                    Method {
                        name: "get key",
                        when: |s| s.spare,
                        tasks: &[
                            Task::Do(Step { act: Do::Fetch, when: |s| s.spare, then: |s| s.key = true, done: |s| s.key }),
                            Task::Do(Step { act: Do::Unlock, when: |s| s.key, then: |s| s.open = true, done: |s| s.open }),
                        ],
                    },
                ]),
                Task::Do(Step { act: Do::Enter, when: |s| s.open, then: |s| s.inside = true, done: |s| s.inside }),
            ],
        },
        Method { name: "window", when: |s| s.window, tasks: &[Task::Do(Step { act: Do::Climb, when: |s| s.window, then: |s| s.inside = true, done: |s| s.inside })] },
    ]);

    fn acts(s: &S) -> Vec<Do> {
        plan(&HOUSE, s).map_or(vec![], |p| p.steps.iter().map(|d| d.act).collect())
    }

    #[test]
    fn a_plan_uses_what_earlier_steps_will_have_done() {
        assert_eq!(acts(&S { spare: true, ..S::default() }), [Do::Fetch, Do::Unlock, Do::Enter]);
        assert_eq!(acts(&S { key: true, ..S::default() }), [Do::Unlock, Do::Enter]);
    }

    #[test]
    fn it_backs_up_to_the_next_method_and_plans_nothing_when_none_will_do() {
        assert_eq!(acts(&S { window: true, ..S::default() }), [Do::Climb]);
        assert!(acts(&S::default()).is_empty());
        assert!(acts(&S { inside: true, open: true, ..S::default() }).is_empty(), "it is done already");
    }

    #[test]
    fn a_runner_moves_on_as_steps_are_done_and_replans_when_one_cannot_be() {
        let mut r = Runner::default();
        let mut s = S { spare: true, window: true, ..S::default() };
        assert_eq!(r.tick(&HOUSE, &s), Some((Do::Fetch, true)));
        assert_eq!(r.tick(&HOUSE, &s), Some((Do::Fetch, false)));
        s.key = true;
        assert_eq!(r.tick(&HOUSE, &s).map(|a| a.0), Some(Do::Unlock));
        // The key is lost and there is no other: in by the window.
        s.key = false;
        s.spare = false;
        assert_eq!(r.tick(&HOUSE, &s), Some((Do::Climb, true)));
        // A better way opens while it is at the worse one.
        s.key = true;
        assert_eq!(r.tick(&HOUSE, &s), Some((Do::Unlock, true)));
    }

    static LOOP: Task<S, Do> = Task::Any(&[Method { name: "again", when: |_| true, tasks: &[Task::Any(&[Method { name: "never", when: |_| true, tasks: &[Task::Do(Step { act: Do::Enter, when: |s| s.open, then: |_| {}, done: |_| false })] }])] }]);

    #[test]
    fn a_domain_that_gets_nowhere_fails() {
        assert!(plan(&LOOP, &S::default()).is_none());
    }
}
