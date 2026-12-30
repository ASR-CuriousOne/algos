use core::fmt;
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    hash::Hash,
    io,
};

#[derive(Debug, PartialEq, Eq)]
enum RunOutcome<S, A> {
    Accepted(S),
    Rejected(S),
    MissingTransition { state: S, symbol: A },
}

type Step<S, A> = (S, A, S);

struct Dfa<S, A> {
    transitions: HashMap<(S, A), S>,
    accept_states: HashSet<S>,
    start_state: S,
}

impl<S, A> Dfa<S, A>
where
    S: Copy + Eq + Hash,
    A: Copy + Eq + Hash,
{
    fn new(start_state: S, accept_states: impl IntoIterator<Item = S>) -> Self {
        Self {
            transitions: HashMap::new(),
            accept_states: accept_states.into_iter().collect(),
            start_state,
        }
    }

    fn add_transition(mut self, curr_state: S, symbol: A, new_state: S) -> Self {
        self.transitions.insert((curr_state, symbol), new_state);
        self
    }

    fn add_transitions(mut self, edges: impl IntoIterator<Item = (S, A, S)>) -> Self {
        for (curr_state, symbol, new_state) in edges {
            self.transitions.insert((curr_state, symbol), new_state);
        }
        self
    }

    fn step(&self, curr_state: S, symbol: A) -> Option<S> {
        self.transitions.get(&(curr_state, symbol)).copied()
    }

    fn run(&self, input: impl IntoIterator<Item = A>) -> RunOutcome<S, A> {
        let mut curr_state = self.start_state;
        for symbol in input {
            let Some(next_state) = self.step(curr_state, symbol) else {
                return RunOutcome::MissingTransition {
                    state: curr_state,
                    symbol,
                };
            };

            curr_state = next_state;
        }

        if self.accept_states.contains(&curr_state) {
            RunOutcome::Accepted(curr_state)
        } else {
            RunOutcome::Rejected(curr_state)
        }
    }

    fn simulate(&self, input: impl IntoIterator<Item = A>) -> bool {
        matches!(self.run(input), RunOutcome::Accepted(_))
    }

    fn trace(&self, input: impl IntoIterator<Item = A>) -> (Vec<Step<S, A>>, RunOutcome<S, A>) {
        let mut curr_state = self.start_state;
        let mut trace = Vec::new();

        for symbol in input {
            let Some(next_state) = self.step(curr_state, symbol) else {
                return (
                    trace,
                    RunOutcome::MissingTransition {
                        state: curr_state,
                        symbol,
                    },
                );
            };
            trace.push((curr_state, symbol, next_state));
            curr_state = next_state;
        }

        if self.accept_states.contains(&curr_state) {
            (trace, RunOutcome::Accepted(curr_state))
        } else {
            (trace, RunOutcome::Rejected(curr_state))
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Parity {
    Even,
    Odd,
}

impl fmt::Display for Parity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Parity::Even => f.pad("Even"),
            Parity::Odd => f.pad("Odd"),
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let dfa = Dfa::new(Parity::Even, [Parity::Odd])
        .add_transition(Parity::Even, '0', Parity::Even)
        .add_transitions([
            (Parity::Even, '1', Parity::Odd),
            (Parity::Odd, '0', Parity::Odd),
            (Parity::Odd, '1', Parity::Even),
        ]);

    loop {
        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 {
            break;
        }

        let tape = input.trim();

        if tape == "exit" {
            break;
        }

        let (trace, outcome) = dfa.trace(tape.chars());

        for (curr_state, symbol, next_state) in trace {
            println!("{curr_state:>4} {symbol} {next_state:>4}");
        }

        match outcome {
            RunOutcome::Accepted(final_state) => {
                println!("Input Accepted with final state [{final_state}]");
            }
            RunOutcome::Rejected(final_state) => {
                println!("Input Rejected with final state [{final_state}]");
            }

            RunOutcome::MissingTransition { state, symbol } => {
                println!(
                    "Input contains a missing transition from [{state}] with symbol '{symbol}'"
                );
            }
        }

        println!();
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn odd_ones_dfa() -> Dfa<Parity, char> {
        Dfa::new(Parity::Even, [Parity::Odd])
            .add_transition(Parity::Even, '0', Parity::Even)
            .add_transition(Parity::Even, '1', Parity::Odd)
            .add_transition(Parity::Odd, '0', Parity::Odd)
            .add_transition(Parity::Odd, '1', Parity::Even)
    }

    #[test]
    fn parity_run_and_simulate() {
        let dfa = odd_ones_dfa();

        assert_eq!(dfa.run("000".chars()), RunOutcome::Rejected(Parity::Even));
        assert_eq!(dfa.run("001".chars()), RunOutcome::Accepted(Parity::Odd));
        assert_eq!(dfa.run("1010".chars()), RunOutcome::Rejected(Parity::Even));
        assert_eq!(dfa.run("111".chars()), RunOutcome::Accepted(Parity::Odd));
        assert_eq!(dfa.run("10110".chars()), RunOutcome::Accepted(Parity::Odd));

        assert!(!dfa.simulate("".chars()));
        assert!(dfa.simulate("1".chars()));
        assert!(!dfa.simulate("11".chars()));
    }

    #[test]
    fn empty_input_accepted_when_start_is_accept() {
        let dfa = Dfa::new(Parity::Even, [Parity::Even]).add_transitions([
            (Parity::Even, '0', Parity::Even),
            (Parity::Even, '1', Parity::Odd),
            (Parity::Odd, '0', Parity::Odd),
            (Parity::Odd, '1', Parity::Even),
        ]);

        assert_eq!(dfa.run("".chars()), RunOutcome::Accepted(Parity::Even));
        let (steps, outcome) = dfa.trace("".chars());
        assert!(steps.is_empty());
        assert_eq!(outcome, RunOutcome::Accepted(Parity::Even));
    }

    #[test]
    fn trace_records_steps_and_missing_transition() {
        let dfa = odd_ones_dfa();

        let (steps, outcome) = dfa.trace("101".chars());
        assert_eq!(
            steps,
            vec![
                (Parity::Even, '1', Parity::Odd),
                (Parity::Odd, '0', Parity::Odd),
                (Parity::Odd, '1', Parity::Even),
            ]
        );
        assert_eq!(outcome, RunOutcome::Rejected(Parity::Even));

        let (steps, outcome) = dfa.trace("10x1".chars());
        assert_eq!(
            steps,
            vec![
                (Parity::Even, '1', Parity::Odd),
                (Parity::Odd, '0', Parity::Odd),
            ]
        );
        assert_eq!(
            outcome,
            RunOutcome::MissingTransition {
                state: Parity::Odd,
                symbol: 'x',
            }
        );
        assert!(!dfa.simulate("10x1".chars()));
    }

    #[test]
    fn binary_divisible_by_3_with_add_transitions() {
        // States are remainder mod 3 (0, 1, 2); alphabet is bit u8 (0 or 1)
        let dfa = Dfa::new(0_u8, [0_u8]).add_transitions([
            (0, 0, 0),
            (0, 1, 1),
            (1, 0, 2),
            (1, 1, 0),
            (2, 0, 1),
            (2, 1, 2),
        ]);

        for n in 0_u32..=64 {
            let bits: Vec<u8> = format!("{n:b}").bytes().map(|b| b - b'0').collect();
            assert_eq!(dfa.simulate(bits), n.is_multiple_of(3), "failed for {n}");
        }
    }
}
