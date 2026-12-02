//! Budget inputs are separate from the issue-dag carrier and profile.

use std::collections::BTreeMap;

use issue_dag_bundle::parse_strict_json;
use issue_dag_core::{Graph, IssueRef, Observations, Observed};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use serde_json::{Map, Value, json};

pub type Catalog = BTreeMap<String, Limit>;
pub type Deltas = BTreeMap<String, i64>;
pub type Claims = BTreeMap<IssueRef, Deltas>;

#[derive(Debug)]
pub struct Limit {
    pub capacity: u64,
    pub used: u64,
    pub basis: String,
    pub measured_at: String,
}

#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub problem: String,
    pub detail: Value,
}

fn exact<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Map<String, Value>> {
    value.as_object().filter(|object| {
        object.len() == keys.len() && keys.iter().all(|key| object.contains_key(*key))
    })
}

fn name(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

pub fn catalog(text: &str) -> Result<Catalog, Failure> {
    let invalid = |problem| Failure {
        code: "budget.catalog_invalid",
        problem,
        detail: Value::Null,
    };
    let data =
        parse_strict_json(text, "budget catalog").map_err(|error| invalid(error.to_string()))?;
    let root = exact(&data, &["schema", "budgets"])
        .filter(|root| root["schema"] == "taskalisk-budget-catalog/1")
        .ok_or_else(|| invalid("expected a taskalisk-budget-catalog/1 object".to_owned()))?;
    let budgets = root["budgets"]
        .as_object()
        .filter(|budgets| !budgets.is_empty())
        .ok_or_else(|| invalid("the budget catalog must name at least one budget".to_owned()))?;
    budgets
        .iter()
        .map(|(key, value)| {
            let limit = parse_limit(value).filter(|_| name(key)).ok_or_else(|| {
                invalid(format!(
                    "invalid capacity, usage, basis, date or name for budget {key:?}"
                ))
            })?;
            Ok((key.clone(), limit))
        })
        .collect()
}

fn parse_limit(value: &Value) -> Option<Limit> {
    let fields = exact(value, &["capacity", "used", "basis", "measured_at"])?;
    let basis = fields["basis"]
        .as_str()
        .filter(|text| !text.trim().is_empty())?;
    let date = fields["measured_at"]
        .as_str()
        .filter(|date| valid_date(date))?;
    Some(Limit {
        capacity: fields["capacity"].as_u64()?,
        used: fields["used"].as_u64()?,
        basis: basis.to_owned(),
        measured_at: date.to_owned(),
    })
}

fn valid_date(date: &str) -> bool {
    let [year, month, day]: [&str; 3] = match date.split('-').collect::<Vec<_>>().try_into() {
        Ok(parts) => parts,
        Err(_) => return false,
    };
    if year.len() != 4
        || month.len() != 2
        || day.len() != 2
        || ![year, month, day]
            .into_iter()
            .all(|part| part.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let year: u16 = year.parse().unwrap_or_default();
    let max = match month {
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => 31,
        "04" | "06" | "09" | "11" => 30,
        "02" if year.is_multiple_of(4)
            && (!year.is_multiple_of(100) || year.is_multiple_of(400)) =>
        {
            29
        }
        "02" => 28,
        _ => return false,
    };
    year > 0 && (1..=max).contains(&day.parse::<u8>().unwrap_or_default())
}

pub fn claims(
    graph: &Graph,
    observations: &Observations,
    catalog: &Catalog,
) -> Result<Claims, Failure> {
    let mut claims = Claims::new();
    for (issue, node) in &graph.nodes {
        // The core planner has already established trust for the author and
        // all body editors. Do not inspect a body for an excluded node.
        if node.complete || node.untrusted || node.opaque {
            continue;
        }
        let Some(Observed::Value(body)) = observations.bodies.get(issue) else {
            continue;
        };
        let invalid = |problem| Failure {
            code: "budget.declaration_invalid",
            problem,
            detail: json!({"issue": issue.to_string()}),
        };
        let Some(raw) = declaration_block(&body.text).map_err(invalid)? else {
            continue;
        };
        let declaration = parse_strict_json(&raw, "budget declaration")
            .map_err(|error| invalid(error.to_string()))?;
        let deltas = exact(&declaration, &["schema", "deltas"])
            .filter(|fields| fields["schema"] == "taskalisk-budget/1")
            .and_then(|fields| fields["deltas"].as_object())
            .filter(|deltas| !deltas.is_empty())
            .ok_or_else(|| {
                invalid("expected a taskalisk-budget/1 object with signed deltas".to_owned())
            })?;
        let mut task = Deltas::new();
        for (budget, value) in deltas {
            if !catalog.contains_key(budget) {
                return Err(Failure {
                    code: "budget.unknown_budget",
                    problem: format!("issue {issue} declares an unknown budget {budget:?}"),
                    detail: json!({"issue": issue.to_string(), "budget": budget}),
                });
            }
            let amount = value.as_i64().ok_or_else(|| {
                invalid(format!(
                    "budget {budget:?} needs a signed 64-bit integer delta"
                ))
            })?;
            task.insert(budget.clone(), amount);
        }
        claims.insert(issue.clone(), task);
    }
    Ok(claims)
}

fn declaration_block(body: &str) -> Result<Option<String>, String> {
    let mut found = None;
    let mut collecting = false;
    let mut nested = 0;
    for event in Parser::new(body) {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if nested == 0 && info.as_ref() == "taskalisk-budget" =>
            {
                if found.is_some() {
                    return Err("an issue may declare only one taskalisk-budget block".to_owned());
                }
                found = Some(String::new());
                collecting = true;
            }
            Event::Start(_) => nested += 1,
            Event::End(TagEnd::CodeBlock) if collecting => collecting = false,
            Event::End(_) => nested -= 1,
            Event::Text(text) if collecting => {
                if let Some(found) = &mut found {
                    found.push_str(&text);
                }
            }
            _ => {}
        }
    }
    Ok(found)
}
