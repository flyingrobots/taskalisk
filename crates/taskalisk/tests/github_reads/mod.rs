//! The read allow list for a fake `gh` call log: a test that must make no
//! GitHub write asserts that every logged call is one of these reads.

/// The `gh` reads a read-only command makes, as a fake `gh` logs them:
/// `repo view --json F --jq F`, `pr list` with listing flags, REST `api PATH`
/// with only `--paginate`, `--slurp` and `--jq`, and `api graphql` with `-f`
/// and `-F` variables whose document is a query. Anything else, including a
/// method override, a field on a REST call, `--input` or a GraphQL mutation,
/// is not a read.
pub fn is_github_read(call: &[String]) -> bool {
    let args: Vec<&str> = call.iter().map(String::as_str).collect();
    let flags_with_values = |rest: &[&str], valued: &[&str], bare: &[&str]| {
        let mut rest = rest.iter();
        while let Some(flag) = rest.next() {
            if valued.contains(flag) {
                if rest.next().is_none() {
                    return false;
                }
            } else if !bare.contains(flag) {
                return false;
            }
        }
        true
    };
    match args.as_slice() {
        ["repo", "view", rest @ ..] => flags_with_values(rest, &["--json", "--jq"], &[]),
        ["pr", "list", rest @ ..] => flags_with_values(
            rest,
            &["--repo", "--state", "--limit", "--json", "--jq"],
            &[],
        ),
        ["api", "graphql", rest @ ..] => {
            let mut documents = 0;
            let mut rest = rest.iter();
            while let Some(flag) = rest.next() {
                let (true, Some(field)) = (matches!(*flag, "-f" | "-F"), rest.next()) else {
                    return false;
                };
                let Some((key, value)) = field.split_once('=') else {
                    return false;
                };
                if value.starts_with('@') {
                    return false;
                }
                if key == "query" {
                    documents += 1;
                    let document = value.trim_start();
                    if !document.starts_with("query") || document.contains("mutation") {
                        return false;
                    }
                }
            }
            documents == 1
        }
        ["api", rest @ ..] => {
            let mut paths = 0;
            let mut rest = rest.iter();
            while let Some(arg) = rest.next() {
                match *arg {
                    "--paginate" | "--slurp" => {}
                    "--jq" => {
                        if rest.next().is_none() {
                            return false;
                        }
                    }
                    path if !path.starts_with('-') && path != "graphql" => paths += 1,
                    _ => return false,
                }
            }
            paths == 1
        }
        _ => false,
    }
}
