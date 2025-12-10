pub mod parsing;

use anyhow::Result;
use parsing::Tree;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    str::Chars,
};

fn main() {
    main_impl().unwrap()
}

fn main_impl() -> Result<()> {
    let args = std::env::args_os();
    for arg in args.into_iter().skip(1) {
        println!("Processing file: {arg:?}");
        let file = File::open(arg)?;
        let reader = BufReader::new(file);
        let mut engine = Engine::new();
        for line in reader.lines() {
            let line = line?;
            engine.run(line)?;
        }
    }

    anyhow::Ok(())
}

struct Engine {
    pub rules: Vec<Rule>,
}

struct Rule {
    pub input: Pattern,
    pub output: Pattern,
}

enum Pattern {}

impl Engine {
    pub fn run(&mut self, line: String) -> Result<()> {
        self.run_impl(Tree::parse(&line)?)
    }

    fn run_impl(&mut self, t: Tree) -> Result<()> {
        todo!()
    }

    fn new() -> Self {
        Self { rules: todo!() }
    }
}
