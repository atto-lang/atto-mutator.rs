mod input;
use std::io;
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
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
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
            run(include_str!("../../examples/input.txt"), &[]).unwrap(),
            "le survived\nge killed\nfalse killed\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("lt 1", &[]).is_err());
    }
}
