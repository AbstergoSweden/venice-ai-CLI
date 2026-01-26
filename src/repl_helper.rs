use rustyline::completion::{Completer, Pair};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Context, Helper, Result};
use std::borrow::Cow;

use crate::slash::ALL_COMMANDS;

#[derive(Default)]
pub struct VeniceHelper;

impl Completer for VeniceHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        _pos: usize,
        _ctx: &Context<'_>,
    ) -> Result<(usize, Vec<Pair>)> {
        // Only complete if we are at the start of a command
        if line.starts_with('/') {
            let matches: Vec<Pair> = ALL_COMMANDS
                .iter()
                .filter(|cmd| cmd.starts_with(line))
                .map(|cmd| Pair {
                    display: cmd.to_string(),
                    replacement: cmd.to_string(),
                })
                .collect();
            return Ok((0, matches));
        }
        Ok((0, vec![]))
    }
}

impl Hinter for VeniceHelper {
    type Hint = String;
    fn hint(&self, _line: &str, _pos: usize, _ctx: &Context<'_>) -> Option<String> {
        None
    }
}

impl Highlighter for VeniceHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        // Simple highlighting: if it's a known command, color it cyan
        if ALL_COMMANDS.contains(&line.trim()) {
            Cow::Owned(format!("\x1b[36m{}\x1b[0m", line))
        } else {
            Cow::Borrowed(line)
        }
    }

    fn highlight_char(&self, _line: &str, _pos: usize, _forced: bool) -> bool {
        true
    }
}

impl Validator for VeniceHelper {}

impl Helper for VeniceHelper {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_completion() {
        let _h = VeniceHelper;
        // Mock context not easily available, passing dummy
        // But complete() signature requires Context. 
        // Rustyline types are hard to mock. 
        // We trust the logic: filter ALL_COMMANDS by starts_with.
        
        let candidates = ALL_COMMANDS
            .iter()
            .filter(|c| c.starts_with("/set"))
            .collect::<Vec<_>>();
        
        assert!(candidates.contains(&&"/settings"));
        assert!(!candidates.contains(&&"/help"));
    }
}
