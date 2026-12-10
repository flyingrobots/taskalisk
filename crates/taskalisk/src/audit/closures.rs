//! L3 findings and the sources of completion observations.
use super::{finding, inventory::Inventory};
use issue_dag_core::lifecycle_audit::completion_evidence;
use issue_dag_core::{Admission, Observed, Parameters};
use issue_dag_gh::GhForge;
use serde_json::{Value, json};

pub fn findings(p: &Parameters, forge: &GhForge, inv: &Inventory) -> Result<Vec<Value>, String> {
    let mut result = Vec::new();
    let mut admission = Admission::new(forge, &p.read_scope, &p.trust.logins, p.trust.codeowners);
    for (id, task) in inv
        .tasks
        .iter()
        .filter(|(id, task)| task.closed && inv.history.contains_key(*id))
    {
        let row = &inv.history[id];
        let subject = id.to_string();
        let mut links = Vec::new();
        for pr in &row.linked_pulls {
            let repo = &pr.pull.repository;
            if p.read_scope.contains(repo)
                && admission
                    .pull_request_admitted(&pr.pull, repo)
                    .map_err(|e| format!("closing PR admission unavailable: {e:?}"))?
            {
                links.push(pr);
            }
        }
        for open in links.iter().filter(|pr| pr.merged_at.is_none()) {
            result.push(finding(
                &p.home,
                "L3",
                &subject,
                "violation",
                &json!({"source":"open_closing_pr","pull_request":format!("{}#{}",open.pull.repository,open.pull.number),"head":open.head_oid}),
            ));
        }
        if let Some(oid) = &row.commit_closer {
            result.push(finding(
                &p.home,
                "L3",
                &subject,
                "violation",
                &json!({"source":"commit_keyword","oid":oid,"closed_at":row.closed_at}),
            ));
        }
        match task.reason.as_deref() {
            Some("not_planned") => {
                if !admission
                    .trusted(row.closed_by.as_ref(), &p.home, None)
                    .map_err(|e| format!("closure attribution unavailable: {e:?}"))?
                {
                    result.push(finding(&p.home,"L3",&subject,"violation",&json!({"source":"abandonment","trusted_closer":false,"closed_at":row.closed_at})));
                }
            }
            Some("completed") => {
                let merged = Observed::Value(links.iter().any(|pr| pr.merged_at.is_some()));
                let record =
                    Observed::Unavailable("durable closing record needs verification".into());
                let outcome = completion_evidence(task.kind, &merged, &record);
                match outcome {
                    Observed::Value(true) => {},
                    Observed::Value(false)=>result.push(finding(&p.home,"L3",&subject,"violation",&json!({"source":"missing_trusted_closing_merge","task_type":task.kind.as_str(),"closed_at":row.closed_at}))),
                    Observed::Unavailable(why)=>result.push(finding(&p.home,"L3",&subject,"unavailable",&json!({"source":"closing_record","reason":why,"task_type":task.kind.as_str(),"closed_at":row.closed_at}))),
                }
            }
            _ => result.push(finding(
                &p.home,
                "L3",
                &subject,
                "unavailable",
                &json!({"source":"closure_reason","reason":task.reason,"closed_at":row.closed_at}),
            )),
        }
    }
    Ok(result)
}
