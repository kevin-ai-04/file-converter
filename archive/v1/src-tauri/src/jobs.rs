use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tokio::sync::RwLock;

static JOB_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobSnapshot {
    pub id: String,
    pub kind: String,
    pub state: JobState,
    pub progress: u8,
    pub message: String,
    pub output_paths: Vec<String>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

struct JobEntry {
    snapshot: JobSnapshot,
    cancelled: Arc<AtomicBool>,
}

#[derive(Clone, Default)]
pub struct JobRegistry {
    entries: Arc<RwLock<HashMap<String, JobEntry>>>,
}

impl JobRegistry {
    pub async fn create(&self, kind: &str) -> (String, Arc<AtomicBool>) {
        let id = new_job_id();
        let cancelled = Arc::new(AtomicBool::new(false));
        let snapshot = JobSnapshot {
            id: id.clone(),
            kind: kind.to_string(),
            state: JobState::Queued,
            progress: 0,
            message: "Queued".into(),
            output_paths: Vec::new(),
            error: None,
        };
        self.entries.write().await.insert(
            id.clone(),
            JobEntry {
                snapshot,
                cancelled: Arc::clone(&cancelled),
            },
        );
        (id, cancelled)
    }

    pub async fn get(&self, id: &str) -> Option<JobSnapshot> {
        self.entries
            .read()
            .await
            .get(id)
            .map(|entry| entry.snapshot.clone())
    }

    pub async fn update(
        &self,
        id: &str,
        state: JobState,
        progress: u8,
        message: impl Into<String>,
    ) {
        if let Some(entry) = self.entries.write().await.get_mut(id) {
            entry.snapshot.state = state;
            entry.snapshot.progress = progress.min(100);
            entry.snapshot.message = message.into();
        }
    }

    pub async fn complete(&self, id: &str, output_paths: Vec<String>) {
        if let Some(entry) = self.entries.write().await.get_mut(id) {
            entry.snapshot.state = JobState::Completed;
            entry.snapshot.progress = 100;
            entry.snapshot.message = "Completed".into();
            entry.snapshot.output_paths = output_paths;
            entry.snapshot.error = None;
        }
    }

    pub async fn fail(&self, id: &str, error: String) {
        if let Some(entry) = self.entries.write().await.get_mut(id) {
            entry.snapshot.state = JobState::Failed;
            entry.snapshot.message = "Failed".into();
            entry.snapshot.error = Some(error);
        }
    }

    pub async fn cancel(&self, id: &str) -> bool {
        let mut entries = self.entries.write().await;
        let Some(entry) = entries.get_mut(id) else {
            return false;
        };
        if matches!(
            entry.snapshot.state,
            JobState::Completed | JobState::Failed | JobState::Cancelled
        ) {
            return false;
        }
        entry.cancelled.store(true, Ordering::Relaxed);
        entry.snapshot.state = JobState::Cancelled;
        entry.snapshot.message = "Cancelled".into();
        true
    }
}

pub fn is_cancelled(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Relaxed)
}

fn new_job_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let sequence = JOB_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{millis:x}-{sequence:x}")
}
