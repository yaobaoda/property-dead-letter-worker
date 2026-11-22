#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobKind { MaintenanceRequest, TenantDocument, InspectionReminder }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaintenanceJob { pub id: String, pub kind: JobKind, pub attempts: u8, pub payload: String }

#[derive(Debug, PartialEq, Eq)]
pub enum JobDecision { Process, DeadLetter }

pub fn decide_job(job: &MaintenanceJob) -> JobDecision {
    if job.attempts >= 3 || job.payload.trim().is_empty() {
        JobDecision::DeadLetter
    } else {
        JobDecision::Process
    }
}

pub fn parse_job(payload: &str) -> Result<MaintenanceJob, String> {
    let kind = if payload.contains("maintenance_request") { JobKind::MaintenanceRequest }
        else if payload.contains("tenant_document") { JobKind::TenantDocument }
        else if payload.contains("inspection_reminder") { JobKind::InspectionReminder }
        else { return Err("unknown property job kind".into()) };
    let id = field(payload, "id").ok_or_else(|| "job id is required".to_string())?;
    Ok(MaintenanceJob { id, kind, attempts: field(payload, "attempts").and_then(|v| v.parse().ok()).unwrap_or(0), payload: payload.into() })
}

fn field(payload: &str, name: &str) -> Option<String> {
    let marker = format!("\"{name}\":\"");
    payload.split_once(&marker)?.1.split_once('"').map(|(value, _)| value.to_string())
}
