//! The command line. People start the app without one; these are for trying it out and for
//! the tests.
//!
//! - `--stick FOLDER`: use this folder as the memory stick, and look for no other.
//! - `--offscreen`: open the window where it cannot be seen (for automated runs). Not on Wayland,
//!   where the desktop places windows and a window cannot place itself.

use std::path::PathBuf;

#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub stick: Option<PathBuf>,
    pub offscreen: bool,
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Args {
    let mut parsed = Args::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--stick" => parsed.stick = args.next().map(PathBuf::from),
            "--offscreen" => parsed.offscreen = true,
            _ => {}
        }
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_knows_and_skips_the_rest() {
        let args = ["--stick", "C:\\stand-in", "--what", "--offscreen", "--stick"];
        assert_eq!(parse(args.map(String::from)), Args { stick: None, offscreen: true });
        let args = ["--offscreen", "--stick", "C:\\stand-in", "extra"];
        assert_eq!(parse(args.map(String::from)), Args { stick: Some("C:\\stand-in".into()), offscreen: true });
        assert_eq!(parse(Vec::new()), Args::default());
    }
}
