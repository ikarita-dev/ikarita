//! The code with its own way that an address asks (35c): another address, a server action, or a function that a library runs. Each one has a number, as an address has.

use std::collections::{HashMap, VecDeque};

use ikarita_model::{AskFact, RouteStart, StableName, Stop};

use crate::run::ReaderFacts;

/// The numbers of the asked code.
pub(super) struct Asked<'f> {
    numbers: HashMap<&'f Stop, u32>,
    /// The first number after the ones of the routes.
    first: u32,
    pieces: Vec<Option<String>>,
    /// The reader of each function, and the ones that nobody followed yet.
    readers: HashMap<&'f Stop, usize>,
    front: VecDeque<(u32, &'f Stop, usize)>,
}

type Starts<'f> = HashMap<(&'f StableName, &'f str), (&'f RouteStart, usize)>;

impl<'f> Asked<'f> {
    pub(super) fn new(
        routes: impl Iterator<Item = (&'f StableName, &'f str)>,
        starts: &Starts<'f>,
        all: &'f [ReaderFacts],
    ) -> Self {
        let mut numbers = HashMap::new();
        let mut first = 0;
        for route in routes {
            let start = starts.get(&route).and_then(|(start, _)| start.to.as_ref());
            if let Some(to) = start.filter(|_| all.iter().any(|own| !own.facts.asks.is_empty())) {
                numbers.entry(to).or_insert(first);
            }
            first += 1;
        }
        let mut readers = HashMap::new();
        for (reader, own) in all.iter().enumerate() {
            readers.extend(own.facts.functions.iter().map(|own| (&own.at, reader)));
        }
        Asked {
            numbers,
            first,
            pieces: Vec::new(),
            readers,
            front: VecDeque::new(),
        }
    }

    /// The number of the code that a fact asks: a new one for a function that
    /// nobody asked before. None for code that the map does not know.
    pub(super) fn number(&mut self, ask: &'f AskFact) -> Option<u32> {
        if let Some(number) = self.numbers.get(&ask.to) {
            return Some(*number);
        }
        let reader = *self.readers.get(&ask.to)?;
        let number = self.first + u32::try_from(self.pieces.len()).ok()?;
        self.pieces.push(ask.through.clone());
        self.numbers.insert(&ask.to, number);
        self.front.push_back((number, &ask.to, reader));
        Some(number)
    }

    pub(super) fn next(&mut self) -> Option<(u32, &'f Stop, usize)> {
        self.front.pop_front()
    }

    pub(super) fn words(self) -> Vec<Option<String>> {
        self.pieces
    }
}
