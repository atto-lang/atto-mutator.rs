use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}
fn number<T: std::str::FromStr>(value: &str, line: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("line {line}: invalid number {value}"))
}

fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut records = rows(input);
    let (line, header) = records.next().ok_or("missing predicate")?;
    let ["lt", threshold] = header.as_slice() else {
        return Err("expected lt INTEGER".into());
    };
    let threshold: i64 = number(threshold, line)?;
    let mut killed = [false; 3];
    let mut count = 0;
    for (line, f) in records {
        let ["case", value] = f.as_slice() else {
            return Err(format!("line {line}: expected case INTEGER"));
        };
        let x: i64 = number(value, line)?;
        for (found, mutated) in killed
            .iter_mut()
            .zip([x <= threshold, x >= threshold, false])
        {
            *found |= mutated != (x < threshold);
        }
        count += 1;
    }
    if count == 0 {
        return Err("expected at least one case".into());
    }
    Ok(["le", "ge", "false"]
        .into_iter()
        .zip(killed)
        .map(|(name, killed)| format!("{name} {}\n", if killed { "killed" } else { "survived" }))
        .collect())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../examples/input.txt"), &[]).unwrap(),
            "le survived\nge killed\nfalse killed\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("lt 1", &[]).is_err());
    }
}
