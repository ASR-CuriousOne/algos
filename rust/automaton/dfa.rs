use std::{
    collections::{HashMap, HashSet},
    error::Error,
    io,
};

struct Dfa {
    transitions: HashMap<(u64, char), u64>,
    accept_states: HashSet<u64>,
    start_state: u64,
}

impl Dfa {
    fn new(start_state: u64, accept_states: HashSet<u64>) -> Self {
        Self {
            transitions: HashMap::new(),
            accept_states,
            start_state,
        }
    }

    fn add_transition(&mut self, curr_state: u64, input: char, new_state: u64) {
        self.transitions.insert((curr_state, input), new_state);
    }

    #[must_use]
    fn simulate(&self, input_tape: &str) -> bool {
        let mut curr_state = self.start_state;

        for c in input_tape.chars() {
            if let Some(&next_state) = self.transitions.get(&(curr_state, c)) {
                curr_state = next_state;
            } else {
                return false;
            }
        }

        self.accept_states.contains(&curr_state)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut dfa = Dfa::new(0, [1].into_iter().collect());

    dfa.add_transition(0, '0', 0);
    dfa.add_transition(0, '1', 1);
    dfa.add_transition(1, '0', 1);
    dfa.add_transition(1, '1', 0);

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let tape = input.trim();

        if tape == "exit" {
            break;
        }

        let accepted = dfa.simulate(tape);
        println!("{}", if accepted { "Accepted" } else { "Rejected" });
        println!();
    }

    Ok(())
}
