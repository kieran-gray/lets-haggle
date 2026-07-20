use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use anyhow::{Context, Result, anyhow};
use chrono::Utc;
use tracing::{error, warn};

use crate::{
    CheckpointRepository, CheckpointStatus, EventEnvelope, EventRowDecode, EventStoreTrait,
    ProjectionCheckpoint, StoredEventRow, SyncProjector,
};

const MAX_PROJECTOR_ERROR_COUNT: i64 = 5;

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        sync::atomic::{AtomicUsize, Ordering},
    };

    use anyhow::Result;

    use super::*;
    use chrono::Utc;

    use crate::{AppendResult, EventMetadata, StoredEvent, StoredEventRow};

    struct TestEvent;

    impl EventRowDecode for TestEvent {
        fn envelope_from_row(row: &StoredEventRow) -> Result<EventEnvelope<Self>> {
            Ok(EventEnvelope {
                metadata: EventMetadata {
                    aggregate_id: row.aggregate_id.clone(),
                    sequence: row.sequence,
                    event_version: row.event_version,
                    timestamp: Utc::now(),
                    user_id: row.user_id.clone(),
                },
                event: TestEvent,
            })
        }
    }

    struct SharedBatchEventStore {
        events_since_calls: AtomicUsize,
        rows: Vec<StoredEventRow>,
    }

    impl EventStoreTrait for SharedBatchEventStore {
        fn init_schema(&self) -> Result<()> {
            Ok(())
        }

        fn append_batch(&self, _events: Vec<StoredEvent>) -> Result<Vec<AppendResult>> {
            unreachable!()
        }

        fn load_stream(&self, _aggregate_id: &str) -> Result<Vec<StoredEventRow>> {
            unreachable!()
        }

        fn truncate_stream(&self, _aggregate_id: &str) -> Result<u64> {
            unreachable!()
        }

        fn events_since(&self, sequence: i64, limit: i64) -> Result<Vec<StoredEventRow>> {
            self.events_since_calls.fetch_add(1, Ordering::Relaxed);
            Ok(self
                .rows
                .iter()
                .filter(|row| row.sequence > sequence)
                .take(limit as usize)
                .cloned()
                .collect())
        }

        fn max_sequence(&self) -> Result<Option<i64>> {
            Ok(self.rows.last().map(|row| row.sequence))
        }
    }

    #[derive(Default)]
    struct CheckpointState {
        checkpoints: Vec<ProjectionCheckpoint>,
        batch_update_calls: usize,
    }

    struct RecordingCheckpointRepository {
        state: Rc<RefCell<CheckpointState>>,
    }

    impl CheckpointRepository for RecordingCheckpointRepository {
        fn init_schema(&self) -> Result<()> {
            Ok(())
        }

        fn get_checkpoint(&self, projector_name: &str) -> Result<Option<ProjectionCheckpoint>> {
            Ok(self
                .state
                .borrow()
                .checkpoints
                .iter()
                .find(|checkpoint| checkpoint.projector_name == projector_name)
                .cloned())
        }

        fn update_checkpoint(&self, checkpoint: &ProjectionCheckpoint) -> Result<()> {
            self.update_checkpoints(std::slice::from_ref(checkpoint))
        }

        fn update_checkpoints(&self, checkpoints: &[ProjectionCheckpoint]) -> Result<()> {
            if checkpoints.is_empty() {
                return Ok(());
            }
            let mut state = self.state.borrow_mut();
            state.batch_update_calls += 1;
            for checkpoint in checkpoints {
                if let Some(current) = state
                    .checkpoints
                    .iter_mut()
                    .find(|current| current.projector_name == checkpoint.projector_name)
                {
                    *current = checkpoint.clone();
                } else {
                    state.checkpoints.push(checkpoint.clone());
                }
            }
            Ok(())
        }

        fn reset_checkpoint(&self, projector_name: &str) -> Result<()> {
            self.state
                .borrow_mut()
                .checkpoints
                .retain(|checkpoint| checkpoint.projector_name != projector_name);
            Ok(())
        }

        fn get_all_checkpoints(&self) -> Result<Vec<ProjectionCheckpoint>> {
            Ok(self.state.borrow().checkpoints.clone())
        }
    }

    struct RecordingProjector {
        name: String,
        calls: Rc<Cell<usize>>,
    }

    impl SyncProjector<TestEvent> for RecordingProjector {
        fn project_batch(&self, _events: &[EventEnvelope<TestEvent>]) -> Result<()> {
            self.calls.set(self.calls.get() + 1);
            Ok(())
        }

        fn name(&self) -> &str {
            &self.name
        }
    }

    fn checkpoint(
        projector_name: &str,
        sequence: i64,
        status: CheckpointStatus,
        error_count: i64,
    ) -> ProjectionCheckpoint {
        ProjectionCheckpoint {
            projector_name: projector_name.to_string(),
            last_processed_sequence: sequence,
            last_processed_at: Utc::now(),
            updated_at: Utc::now(),
            status,
            error_message: None,
            error_count,
        }
    }

    fn stored_event(sequence: i64) -> StoredEventRow {
        StoredEventRow {
            sequence,
            aggregate_type: "test".to_string(),
            aggregate_id: "aggregate".to_string(),
            event_type: "TestEvent".to_string(),
            event_data: "{}".to_string(),
            event_version: 1,
            created_at: "2026-07-13 00:00:00".to_string(),
            user_id: "user".to_string(),
        }
    }

    #[test]
    fn sync_projectors_at_the_same_checkpoint_share_one_event_batch() {
        let event_store = Rc::new(SharedBatchEventStore {
            events_since_calls: AtomicUsize::new(0),
            rows: vec![stored_event(1)],
        });
        let checkpoint_state = Rc::new(RefCell::new(CheckpointState::default()));
        let first_calls = Rc::new(Cell::new(0));
        let second_calls = Rc::new(Cell::new(0));
        let processor = SyncProjectionProcessor::create(
            event_store.clone(),
            Box::new(RecordingCheckpointRepository {
                state: checkpoint_state.clone(),
            }),
            vec![
                Box::new(RecordingProjector {
                    name: "first".to_string(),
                    calls: first_calls.clone(),
                }),
                Box::new(RecordingProjector {
                    name: "second".to_string(),
                    calls: second_calls.clone(),
                }),
            ],
            100,
        );

        let outcome = processor.process_projections().unwrap();

        assert_eq!(
            outcome,
            ProjectionBatchOutcome {
                starting_sequence: Some(0),
                ending_sequence: Some(1),
            }
        );
        assert!(outcome.processed());
        assert_eq!(event_store.events_since_calls.load(Ordering::Relaxed), 1);
        assert_eq!(first_calls.get(), 1);
        assert_eq!(second_calls.get(), 1);
        assert_eq!(checkpoint_state.borrow().batch_update_calls, 1);
        assert_eq!(checkpoint_state.borrow().checkpoints.len(), 2);
    }

    #[test]
    fn sync_projectors_at_different_checkpoints_fetch_distinct_batches() {
        let event_store = Rc::new(SharedBatchEventStore {
            events_since_calls: AtomicUsize::new(0),
            rows: vec![stored_event(1), stored_event(2), stored_event(3)],
        });
        let checkpoint_state = Rc::new(RefCell::new(CheckpointState {
            checkpoints: vec![
                checkpoint("first", 0, CheckpointStatus::Healthy, 0),
                checkpoint("second", 1, CheckpointStatus::Healthy, 0),
            ],
            batch_update_calls: 0,
        }));
        let first_calls = Rc::new(Cell::new(0));
        let second_calls = Rc::new(Cell::new(0));
        let processor = SyncProjectionProcessor::create(
            event_store.clone(),
            Box::new(RecordingCheckpointRepository {
                state: checkpoint_state,
            }),
            vec![
                Box::new(RecordingProjector {
                    name: "first".to_string(),
                    calls: first_calls.clone(),
                }),
                Box::new(RecordingProjector {
                    name: "second".to_string(),
                    calls: second_calls.clone(),
                }),
            ],
            100,
        );

        let outcome = processor.process_projections().unwrap();

        assert_eq!(outcome.starting_sequence, Some(0));
        assert_eq!(outcome.ending_sequence, Some(3));
        assert!(outcome.processed());
        assert_eq!(event_store.events_since_calls.load(Ordering::Relaxed), 2);
        assert_eq!(first_calls.get(), 1);
        assert_eq!(second_calls.get(), 1);
    }

    #[test]
    fn faulted_sync_projectors_are_excluded_from_the_batch() {
        let event_store = Rc::new(SharedBatchEventStore {
            events_since_calls: AtomicUsize::new(0),
            rows: vec![stored_event(1)],
        });
        let checkpoint_state = Rc::new(RefCell::new(CheckpointState {
            checkpoints: vec![
                checkpoint(
                    "faulted",
                    0,
                    CheckpointStatus::Error,
                    MAX_PROJECTOR_ERROR_COUNT,
                ),
                checkpoint("healthy", 0, CheckpointStatus::Healthy, 0),
            ],
            batch_update_calls: 0,
        }));
        let faulted_calls = Rc::new(Cell::new(0));
        let healthy_calls = Rc::new(Cell::new(0));
        let processor = SyncProjectionProcessor::create(
            event_store.clone(),
            Box::new(RecordingCheckpointRepository {
                state: checkpoint_state,
            }),
            vec![
                Box::new(RecordingProjector {
                    name: "faulted".to_string(),
                    calls: faulted_calls.clone(),
                }),
                Box::new(RecordingProjector {
                    name: "healthy".to_string(),
                    calls: healthy_calls.clone(),
                }),
            ],
            100,
        );

        let outcome = processor.process_projections().unwrap();

        assert!(outcome.processed());
        assert_eq!(event_store.events_since_calls.load(Ordering::Relaxed), 1);
        assert_eq!(faulted_calls.get(), 0);
        assert_eq!(healthy_calls.get(), 1);
    }

    #[test]
    fn sync_projectors_without_events_do_not_report_processing() {
        let event_store = Rc::new(SharedBatchEventStore {
            events_since_calls: AtomicUsize::new(0),
            rows: Vec::new(),
        });
        let checkpoint_state = Rc::new(RefCell::new(CheckpointState::default()));
        let calls = Rc::new(Cell::new(0));
        let processor = SyncProjectionProcessor::create(
            event_store.clone(),
            Box::new(RecordingCheckpointRepository {
                state: checkpoint_state.clone(),
            }),
            vec![Box::new(RecordingProjector {
                name: "projector".to_string(),
                calls: calls.clone(),
            })],
            100,
        );

        let outcome = processor.process_projections().unwrap();

        assert_eq!(outcome.starting_sequence, Some(0));
        assert_eq!(outcome.ending_sequence, Some(0));
        assert!(!outcome.processed());
        assert_eq!(event_store.events_since_calls.load(Ordering::Relaxed), 1);
        assert_eq!(calls.get(), 0);
        assert_eq!(checkpoint_state.borrow().batch_update_calls, 0);
    }

    #[test]
    fn projected_sequence_is_the_lowest_registered_projector_checkpoint() {
        let checkpoint_state = Rc::new(RefCell::new(CheckpointState {
            checkpoints: vec![
                checkpoint("first", 12, CheckpointStatus::Healthy, 0),
                checkpoint("second", 8, CheckpointStatus::Healthy, 0),
            ],
            batch_update_calls: 0,
        }));
        let processor = SyncProjectionProcessor::create(
            Rc::new(SharedBatchEventStore {
                events_since_calls: AtomicUsize::new(0),
                rows: Vec::new(),
            }),
            Box::new(RecordingCheckpointRepository {
                state: checkpoint_state,
            }),
            vec![
                Box::new(RecordingProjector {
                    name: "first".to_string(),
                    calls: Rc::new(Cell::new(0)),
                }),
                Box::new(RecordingProjector {
                    name: "second".to_string(),
                    calls: Rc::new(Cell::new(0)),
                }),
            ],
            100,
        );

        assert_eq!(processor.projected_sequence().unwrap(), 8);
    }

    #[test]
    fn projected_sequence_is_zero_until_every_projector_has_a_checkpoint() {
        let checkpoint_state = Rc::new(RefCell::new(CheckpointState {
            checkpoints: vec![checkpoint("first", 12, CheckpointStatus::Healthy, 0)],
            batch_update_calls: 0,
        }));
        let processor = SyncProjectionProcessor::create(
            Rc::new(SharedBatchEventStore {
                events_since_calls: AtomicUsize::new(0),
                rows: Vec::new(),
            }),
            Box::new(RecordingCheckpointRepository {
                state: checkpoint_state,
            }),
            vec![
                Box::new(RecordingProjector {
                    name: "first".to_string(),
                    calls: Rc::new(Cell::new(0)),
                }),
                Box::new(RecordingProjector {
                    name: "second".to_string(),
                    calls: Rc::new(Cell::new(0)),
                }),
            ],
            100,
        );

        assert_eq!(processor.projected_sequence().unwrap(), 0);
    }
}

pub struct SyncProjectionProcessor<E> {
    event_store: Rc<dyn EventStoreTrait>,
    checkpoint_repository: Box<dyn CheckpointRepository>,
    projectors: HashMap<String, Box<dyn SyncProjector<E>>>,
    batch_size: i64,
}

struct ActiveProjector<'a, E> {
    name: &'a str,
    projector: &'a dyn SyncProjector<E>,
    checkpoint: ProjectionCheckpoint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectionBatchOutcome {
    pub starting_sequence: Option<i64>,
    pub ending_sequence: Option<i64>,
}

impl ProjectionBatchOutcome {
    pub fn processed(&self) -> bool {
        self.starting_sequence
            .zip(self.ending_sequence)
            .is_some_and(|(starting, ending)| ending > starting)
    }
}

impl<E: EventRowDecode> SyncProjectionProcessor<E> {
    pub fn create(
        event_store: Rc<dyn EventStoreTrait>,
        checkpoint_repository: Box<dyn CheckpointRepository>,
        projectors: Vec<Box<dyn SyncProjector<E>>>,
        default_batch_size: i64,
    ) -> Self {
        let projector_map: HashMap<String, Box<dyn SyncProjector<E>>> = projectors
            .into_iter()
            .map(|proj| (proj.name().to_string(), proj))
            .collect();

        Self {
            event_store,
            checkpoint_repository,
            projectors: projector_map,
            batch_size: default_batch_size,
        }
    }

    pub fn process_projections(&self) -> Result<ProjectionBatchOutcome> {
        let mut checkpoint_map: HashMap<String, ProjectionCheckpoint> = self
            .checkpoint_repository
            .get_all_checkpoints()
            .map_err(|e| anyhow!("Failed to fetch all checkpoints: {e}"))?
            .into_iter()
            .map(|cp| (cp.projector_name.clone(), cp))
            .collect();

        let mut projector_groups: BTreeMap<i64, Vec<ActiveProjector<'_, E>>> = BTreeMap::new();

        for (projector_name, projector) in &self.projectors {
            let checkpoint = checkpoint_map
                .remove(projector_name)
                .unwrap_or_else(|| Self::create_initial_checkpoint(projector_name));

            if checkpoint.is_faulted(MAX_PROJECTOR_ERROR_COUNT) {
                warn!("Skipping faulted projector {projector_name} exceeded max error count");
                continue;
            }

            projector_groups
                .entry(checkpoint.last_processed_sequence)
                .or_default()
                .push(ActiveProjector {
                    name: projector_name,
                    projector: projector.as_ref(),
                    checkpoint,
                });
        }

        let starting_sequence = projector_groups.keys().next().copied();
        let mut ending_sequence = None;
        let mut successful_checkpoints = Vec::with_capacity(self.projectors.len());
        let mut errors = Vec::new();

        for (last_sequence, active_projectors) in projector_groups {
            let stored_events = self
                .event_store
                .events_since(last_sequence, self.batch_size)
                .context("Failed to fetch events since checkpoint")?;

            if stored_events.is_empty() {
                ending_sequence = Some(
                    ending_sequence
                        .map_or(last_sequence, |current: i64| current.min(last_sequence)),
                );
                continue;
            }

            let envelopes = Self::decode_events(stored_events)?;
            let Some(last_envelope) = envelopes.last() else {
                continue;
            };
            ending_sequence = Some(
                ending_sequence.map_or(last_envelope.metadata.sequence, |current: i64| {
                    current.min(last_envelope.metadata.sequence)
                }),
            );

            for active in active_projectors {
                let projector_name = active.name;
                let checkpoint = active.checkpoint;

                if let Err(err) = active.projector.project_batch(&envelopes) {
                    let new_error_count = checkpoint.error_count + 1;
                    let error_checkpoint = ProjectionCheckpoint {
                        projector_name: projector_name.to_string(),
                        last_processed_sequence: checkpoint.last_processed_sequence,
                        last_processed_at: checkpoint.last_processed_at,
                        updated_at: Utc::now(),
                        status: CheckpointStatus::Error,
                        error_message: Some(err.to_string()),
                        error_count: new_error_count,
                    };

                    if let Err(update_err) = self
                        .checkpoint_repository
                        .update_checkpoint(&error_checkpoint)
                    {
                        error!(
                            projector = %projector_name,
                            error = %update_err,
                            "Failed to update checkpoint with error state"
                        );
                    }

                    errors.push(format!(
                        "{projector_name}: failed to process batch (attempt {new_error_count}): {err}"
                    ));
                    continue;
                }

                successful_checkpoints.push(ProjectionCheckpoint {
                    projector_name: projector_name.to_string(),
                    last_processed_sequence: last_envelope.metadata.sequence,
                    last_processed_at: last_envelope.metadata.timestamp,
                    updated_at: Utc::now(),
                    status: CheckpointStatus::Healthy,
                    error_message: None,
                    error_count: 0,
                });
            }
        }

        self.checkpoint_repository
            .update_checkpoints(&successful_checkpoints)
            .context("Failed to update checkpoints")?;

        if !errors.is_empty() {
            anyhow::bail!("One or more projectors failed: {}", errors.join("; "))
        }

        Ok(ProjectionBatchOutcome {
            starting_sequence,
            ending_sequence,
        })
    }

    fn decode_events(stored_events: Vec<StoredEventRow>) -> Result<Vec<EventEnvelope<E>>> {
        stored_events
            .into_iter()
            .map(|row| E::envelope_from_row(&row))
            .collect()
    }

    fn create_initial_checkpoint(projector_name: &str) -> ProjectionCheckpoint {
        ProjectionCheckpoint {
            projector_name: projector_name.to_string(),
            last_processed_sequence: 0,
            last_processed_at: Utc::now(),
            updated_at: Utc::now(),
            status: CheckpointStatus::Healthy,
            error_message: None,
            error_count: 0,
        }
    }

    pub fn has_unprocessed_events_after(&self, last_processed: i64) -> Result<bool> {
        self.event_store
            .events_since(last_processed, 1)
            .map(|events| !events.is_empty())
    }

    pub fn projected_sequence(&self) -> Result<i64> {
        let checkpoints = self
            .checkpoint_repository
            .get_all_checkpoints()
            .context("Failed to fetch projection sequence")?
            .into_iter()
            .map(|checkpoint| {
                (
                    checkpoint.projector_name,
                    checkpoint.last_processed_sequence,
                )
            })
            .collect::<HashMap<_, _>>();

        Ok(self
            .projectors
            .keys()
            .map(|name| checkpoints.get(name).copied().unwrap_or(0))
            .min()
            .unwrap_or(0))
    }
}
