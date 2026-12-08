//! History sources: a generated grammar with its campaigns, or an enumerated
//! list that runs in full.

use std::fmt::Debug;

use proptest::strategy::{BoxedStrategy, Strategy};

/// A history built from a generated one so that it enters declared states.
pub struct Constructed<H> {
    pub(crate) name: String,
    pub(crate) enters: Vec<String>,
    pub(crate) build: Box<dyn Fn(&H) -> H>,
}

/// A named history, such as a regression, and the states it must enter.
pub struct Fixed<H> {
    pub(crate) name: String,
    pub(crate) enters: Vec<String>,
    pub(crate) history: H,
}

pub(crate) struct Generated<H> {
    pub(crate) strategy: BoxedStrategy<H>,
    pub(crate) runs: u32,
    pub(crate) fixed_seeds: Vec<u64>,
    pub(crate) bases: usize,
    pub(crate) constructed: Vec<Constructed<H>>,
    pub(crate) fixed: Vec<Fixed<H>>,
}

pub(crate) enum Source<H> {
    Generated(Generated<H>),
    Enumerated(Vec<H>),
}

/// Where a property's histories come from, and the states they must enter.
pub struct Histories<H> {
    pub(crate) source: Source<H>,
    pub(crate) states: Vec<String>,
    pub(crate) measured: Vec<String>,
}

impl<H: Clone + Debug + 'static> Histories<H> {
    /// A generated source: `strategy` is the history grammar. Every campaign
    /// runs 100 generated histories until [`Histories::runs`] says otherwise.
    pub fn generated(strategy: impl Strategy<Value = H> + 'static) -> Self {
        let generated = Generated {
            strategy: strategy.boxed(),
            runs: 100,
            fixed_seeds: Vec::new(),
            bases: 5,
            constructed: Vec::new(),
            fixed: Vec::new(),
        };

        Self {
            source: Source::Generated(generated),
            states: Vec::new(),
            measured: Vec::new(),
        }
    }

    /// Every legal history inside stated finite bounds, in a fixed order.
    /// Every history runs, so a declared state needs no constructed history.
    pub fn enumerated(histories: Vec<H>) -> Self {
        Self {
            source: Source::Enumerated(histories),
            states: Vec::new(),
            measured: Vec::new(),
        }
    }

    /// The run budget of each campaign of a generated source.
    pub fn runs(mut self, runs: u32) -> Self {
        self.generated_mut("runs").runs = runs;
        self
    }

    /// One fixed-seed campaign per seed, beside the random campaign.
    pub fn fixed_seeds(mut self, seeds: &[u64]) -> Self {
        self.generated_mut("fixed_seeds").fixed_seeds = seeds.to_vec();
        self
    }

    /// How many bases each constructed history runs over (5 by default).
    pub fn bases(mut self, bases: usize) -> Self {
        self.generated_mut("bases").bases = bases;
        self
    }

    /// A declared state that the laws depend on. In a generated source, a
    /// constructed history must enter it.
    pub fn state(mut self, state: &str) -> Self {
        self.states.push(state.to_string());
        self
    }

    /// A state that is counted but not required.
    pub fn measured(mut self, state: &str) -> Self {
        self.measured.push(state.to_string());
        self
    }

    /// A constructed history: `build` turns each generated base into a
    /// history that enters every state in `enters`.
    pub fn constructed(
        mut self,
        name: &str,
        enters: &[&str],
        build: impl Fn(&H) -> H + 'static,
    ) -> Self {
        self.generated_mut("constructed")
            .constructed
            .push(Constructed {
                name: name.to_string(),
                enters: enters.iter().map(|state| state.to_string()).collect(),
                build: Box::new(build),
            });
        self
    }

    /// A fixed history, such as a regression. It is not reach.
    pub fn fixed(mut self, name: &str, history: H, enters: &[&str]) -> Self {
        self.generated_mut("fixed").fixed.push(Fixed {
            name: name.to_string(),
            enters: enters.iter().map(|state| state.to_string()).collect(),
            history,
        });
        self
    }

    fn generated_mut(&mut self, option: &str) -> &mut Generated<H> {
        match &mut self.source {
            Source::Generated(generated) => generated,
            Source::Enumerated(_) => {
                panic!("`{option}` belongs to a generated source, not an enumerated one")
            }
        }
    }
}
