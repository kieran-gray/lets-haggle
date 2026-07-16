use std::{cell::RefCell, marker::PhantomData, rc::Rc};

use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};
use tracing::debug;

use crate::{
    Aggregate, AppendResult, CacheExt, CacheTrait, Event, EventStoreTrait, SnapshotStoreTrait,
    StoredEvent, StoredEventRow,
};

pub trait AggregateRepositoryTrait<A: Aggregate> {
    fn load(&self, aggregate_id: &str) -> Result<Option<A>>;
    fn save(
        &self,
        aggregate: &A,
        events: &[A::Event],
        user_id: String,
    ) -> Result<Vec<AppendResult>>;
}

pub fn apply_events<A: Aggregate>(state: Option<A>, events: &[A::Event]) -> Option<A> {
    match state {
        Some(mut aggregate) => {
            for event in events {
                aggregate.apply(event);
            }
            Some(aggregate)
        }
        None => A::from_events(events),
    }
}

fn build_stored_event<A: Aggregate>(event: &A::Event, user_id: &str) -> Result<StoredEvent>
where
    A::Event: Event + Serialize,
{
    Ok(StoredEvent {
        aggregate_type: A::AGGREGATE_TYPE.to_string(),
        aggregate_id: event.aggregate_id(),
        event_type: event.event_type().to_string(),
        event_data: serde_json::to_string(event).context("Failed to serialize event")?,
        event_version: event.event_version(),
        user_id: user_id.to_string(),
    })
}

fn fold<A: Aggregate>(stored_events: Vec<StoredEventRow>) -> Result<Option<A>>
where
    A::Event: DeserializeOwned + Event,
{
    let mut events = Vec::with_capacity(stored_events.len());
    for stored in stored_events {
        let event: A::Event =
            serde_json::from_str(&stored.event_data).context("Failed to deserialize event")?;
        events.push(event);
    }
    Ok(A::from_events(&events))
}

#[derive(Clone)]
pub struct CachedAggregateRepository<A: Aggregate> {
    event_store: Rc<dyn EventStoreTrait>,
    cache: Rc<dyn CacheTrait>,
    _phantom: PhantomData<A>,
}

impl<A: Aggregate> CachedAggregateRepository<A>
where
    A::Event: DeserializeOwned + Serialize + Event,
{
    pub fn new(event_store: Rc<dyn EventStoreTrait>, cache: Rc<dyn CacheTrait>) -> Self {
        Self {
            event_store,
            cache,
            _phantom: PhantomData,
        }
    }

    fn cache_key(aggregate_id: &str) -> String {
        format!("aggregate:{}:{}", A::AGGREGATE_TYPE, aggregate_id)
    }

    fn load_from_event_store(&self, aggregate_id: &str) -> Result<Option<A>> {
        let stored_events = self
            .event_store
            .load_stream(aggregate_id)
            .context("Failed to load events from store")?;

        fold::<A>(stored_events)
    }

    fn invalidate_cache(&self, cache_key: &str) {
        if let Err(error) = self.cache.clear(cache_key.to_string()) {
            debug!(cache_key, error = %error, "Failed to clear aggregate cache");
        }
    }
}

impl<A: Aggregate> AggregateRepositoryTrait<A> for CachedAggregateRepository<A>
where
    A::Event: DeserializeOwned + Serialize + Event,
{
    fn load(&self, aggregate_id: &str) -> Result<Option<A>> {
        let cache_key = Self::cache_key(aggregate_id);

        if let Ok(Some(aggregate)) = self.cache.get::<A>(cache_key.clone()) {
            debug!(cache_key = %cache_key, "Aggregate cache HIT");
            return Ok(Some(aggregate));
        }

        debug!(cache_key = %cache_key, "Aggregate cache MISS - loading from event store");
        self.load_from_event_store(aggregate_id)
    }

    fn save(
        &self,
        aggregate: &A,
        events: &[A::Event],
        user_id: String,
    ) -> Result<Vec<AppendResult>> {
        if events.is_empty() {
            return Ok(Vec::new());
        }
        let cache_key = Self::cache_key(&aggregate.aggregate_id());
        let stored_events = events
            .iter()
            .map(|event| build_stored_event::<A>(event, &user_id))
            .collect::<Result<Vec<_>>>()?;

        let mut results = Vec::with_capacity(stored_events.len());
        for stored_event in stored_events {
            match self.event_store.append(stored_event) {
                Ok(result) => results.push(result),
                Err(error) => {
                    self.invalidate_cache(&cache_key);
                    return Err(error);
                }
            }
        }

        debug!(cache_key = %cache_key, "Caching updated aggregate after save");
        if let Err(e) = self.cache.set(cache_key.clone(), aggregate) {
            debug!(cache_key = %cache_key, error = %e, "Failed to cache aggregate - will rebuild from events on next load");
            self.invalidate_cache(&cache_key);
        }

        Ok(results)
    }
}

const SNAPSHOT_AFTER_EVENTS: usize = 16;

#[derive(Clone)]
struct LoadMemo {
    aggregate_id: String,
    tail_len: usize,
}

#[derive(Clone)]
pub struct SnapshottingAggregateRepository<A: Aggregate> {
    event_store: Rc<dyn EventStoreTrait>,
    snapshot_store: Rc<dyn SnapshotStoreTrait>,
    last_load: RefCell<Option<LoadMemo>>,
    _phantom: PhantomData<A>,
}

impl<A: Aggregate> SnapshottingAggregateRepository<A>
where
    A::Event: DeserializeOwned + Serialize + Event,
{
    pub fn new(
        event_store: Rc<dyn EventStoreTrait>,
        snapshot_store: Rc<dyn SnapshotStoreTrait>,
    ) -> Self {
        Self {
            event_store,
            snapshot_store,
            last_load: RefCell::new(None),
            _phantom: PhantomData,
        }
    }

    fn apply_tail(mut state: A, tail: Vec<StoredEventRow>) -> Result<A> {
        for stored in tail {
            let event: A::Event =
                serde_json::from_str(&stored.event_data).context("Failed to deserialize event")?;
            state.apply(&event);
        }
        Ok(state)
    }

    fn remember(&self, aggregate_id: &str, tail_len: usize) {
        *self.last_load.borrow_mut() = Some(LoadMemo {
            aggregate_id: aggregate_id.to_string(),
            tail_len,
        });
    }

    fn tail_before_save(&self, aggregate_id: &str) -> usize {
        if let Some(memo) = self.last_load.borrow_mut().take()
            && memo.aggregate_id == aggregate_id
        {
            return memo.tail_len;
        }
        let snapshot_version = self
            .snapshot_store
            .load(A::AGGREGATE_TYPE, aggregate_id)
            .ok()
            .flatten()
            .map(|s| s.version)
            .unwrap_or(0);
        self.event_store
            .count_stream_after(aggregate_id, snapshot_version)
            .unwrap_or(0) as usize
    }
}

impl<A: Aggregate> AggregateRepositoryTrait<A> for SnapshottingAggregateRepository<A>
where
    A::Event: DeserializeOwned + Serialize + Event,
{
    fn load(&self, aggregate_id: &str) -> Result<Option<A>> {
        let Some(snapshot) = self
            .snapshot_store
            .load(A::AGGREGATE_TYPE, aggregate_id)
            .context("Failed to load aggregate snapshot")?
        else {
            let rows = self
                .event_store
                .load_stream(aggregate_id)
                .context("Failed to load events from store")?;
            self.remember(aggregate_id, rows.len());
            return fold::<A>(rows);
        };
        let state: A = serde_json::from_str(&snapshot.state)
            .context("Failed to deserialize snapshot state")?;
        let tail = self
            .event_store
            .load_stream_after(aggregate_id, snapshot.version)
            .context("Failed to load events after snapshot")?;
        self.remember(aggregate_id, tail.len());
        Ok(Some(Self::apply_tail(state, tail)?))
    }

    fn save(
        &self,
        aggregate: &A,
        events: &[A::Event],
        user_id: String,
    ) -> Result<Vec<AppendResult>> {
        if events.is_empty() {
            return Ok(Vec::new());
        }
        let aggregate_id = aggregate.aggregate_id();
        let tail_len = self.tail_before_save(&aggregate_id) + events.len();

        let mut results = Vec::new();
        for event in events {
            let stored = build_stored_event::<A>(event, &user_id)?;
            results.push(self.event_store.append(stored)?);
        }

        if tail_len >= SNAPSHOT_AFTER_EVENTS
            && let Some(latest) = results.last()
        {
            match serde_json::to_string(aggregate) {
                Ok(state) => {
                    if let Err(e) = self.snapshot_store.save(
                        A::AGGREGATE_TYPE,
                        &aggregate_id,
                        latest.sequence,
                        &state,
                    ) {
                        debug!(aggregate_id = %aggregate_id, error = %e, "Failed to save aggregate snapshot; tail will be replayed");
                    }
                }
                Err(e) => {
                    debug!(aggregate_id = %aggregate_id, error = %e, "Failed to serialize aggregate snapshot");
                }
            }
        }

        Ok(results)
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;
    use std::collections::HashMap;
    use std::convert::Infallible;
    use std::sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    use chrono::Utc;
    use serde::{Deserialize, Serialize, Serializer};

    use crate::{CacheError, SnapshotRow, SnapshotStoreTrait};

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct Incremented {
        id: String,
        by: i64,
    }

    impl Event for Incremented {
        fn event_type(&self) -> &str {
            "Incremented"
        }
        fn aggregate_id(&self) -> String {
            self.id.clone()
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct Counter {
        id: String,
        total: i64,
    }

    impl Aggregate for Counter {
        const AGGREGATE_TYPE: &'static str = "counter";
        type Command = ();
        type Error = Infallible;
        type Event = Incremented;

        fn aggregate_id(&self) -> String {
            self.id.clone()
        }
        fn apply(&mut self, event: &Incremented) {
            self.total += event.by;
        }
        fn handle_command(_: Option<&Self>, _: ()) -> Result<Vec<Incremented>, Infallible> {
            Ok(vec![])
        }
        fn from_events(events: &[Incremented]) -> Option<Self> {
            let mut state: Option<Counter> = None;
            for e in events {
                match &mut state {
                    None => {
                        state = Some(Counter {
                            id: e.id.clone(),
                            total: e.by,
                        })
                    }
                    Some(s) => s.total += e.by,
                }
            }
            state
        }
    }

    fn serialize_unless_failing<S>(failing: &bool, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if *failing {
            return Err(serde::ser::Error::custom("serialization failed"));
        }
        serializer.serialize_bool(false)
    }

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct FallibleIncremented {
        id: String,
        by: i64,
        #[serde(serialize_with = "serialize_unless_failing")]
        failing: bool,
    }

    impl Event for FallibleIncremented {
        fn event_type(&self) -> &str {
            "FallibleIncremented"
        }

        fn aggregate_id(&self) -> String {
            self.id.clone()
        }
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct FallibleCounter {
        id: String,
        total: i64,
    }

    impl Aggregate for FallibleCounter {
        const AGGREGATE_TYPE: &'static str = "fallible_counter";
        type Command = ();
        type Error = Infallible;
        type Event = FallibleIncremented;

        fn aggregate_id(&self) -> String {
            self.id.clone()
        }

        fn apply(&mut self, event: &FallibleIncremented) {
            self.total += event.by;
        }

        fn handle_command(_: Option<&Self>, _: ()) -> Result<Vec<FallibleIncremented>, Infallible> {
            Ok(Vec::new())
        }

        fn from_events(events: &[FallibleIncremented]) -> Option<Self> {
            events.first().map(|first| Self {
                id: first.id.clone(),
                total: events.iter().map(|event| event.by).sum(),
            })
        }
    }

    struct MemEventStore {
        rows: Mutex<Vec<StoredEventRow>>,
    }

    impl MemEventStore {
        fn new() -> Self {
            Self {
                rows: Mutex::new(Vec::new()),
            }
        }
    }

    impl EventStoreTrait for MemEventStore {
        fn init_schema(&self) -> Result<()> {
            Ok(())
        }
        fn append(&self, event: StoredEvent) -> Result<AppendResult> {
            let mut rows = self.rows.lock().unwrap();
            let sequence = rows.len() as i64 + 1;
            rows.push(StoredEventRow {
                sequence,
                aggregate_type: event.aggregate_type,
                aggregate_id: event.aggregate_id,
                event_type: event.event_type,
                event_data: event.event_data,
                event_version: event.event_version,
                created_at: "2026-07-08 00:00:00".to_string(),
                user_id: event.user_id,
            });
            Ok(AppendResult {
                sequence,
                timestamp: Utc::now(),
            })
        }
        fn load_stream(&self, aggregate_id: &str) -> Result<Vec<StoredEventRow>> {
            Ok(self
                .rows
                .lock()
                .unwrap()
                .iter()
                .filter(|r| r.aggregate_id == aggregate_id)
                .cloned()
                .collect())
        }
        fn events_since(&self, sequence: i64, limit: i64) -> Result<Vec<StoredEventRow>> {
            Ok(self
                .rows
                .lock()
                .unwrap()
                .iter()
                .filter(|r| r.sequence > sequence)
                .take(limit as usize)
                .cloned()
                .collect())
        }
        fn truncate_stream(&self, aggregate_id: &str) -> Result<u64> {
            let mut rows = self.rows.lock().unwrap();
            let before = rows.len();
            rows.retain(|r| r.aggregate_id != aggregate_id);
            Ok((before - rows.len()) as u64)
        }
        fn max_sequence(&self) -> Result<Option<i64>> {
            Ok(self.rows.lock().unwrap().last().map(|r| r.sequence))
        }
    }

    struct FailingEventStore {
        append_calls: AtomicUsize,
        fail_on_call: usize,
    }

    impl EventStoreTrait for FailingEventStore {
        fn init_schema(&self) -> Result<()> {
            Ok(())
        }

        fn append(&self, _event: StoredEvent) -> Result<AppendResult> {
            let call = self.append_calls.fetch_add(1, Ordering::Relaxed) + 1;
            if call == self.fail_on_call {
                anyhow::bail!("append failed")
            }
            Ok(AppendResult {
                sequence: call as i64,
                timestamp: Utc::now(),
            })
        }

        fn load_stream(&self, _aggregate_id: &str) -> Result<Vec<StoredEventRow>> {
            Ok(Vec::new())
        }

        fn truncate_stream(&self, _aggregate_id: &str) -> Result<u64> {
            Ok(0)
        }

        fn events_since(&self, _sequence: i64, _limit: i64) -> Result<Vec<StoredEventRow>> {
            Ok(Vec::new())
        }

        fn max_sequence(&self) -> Result<Option<i64>> {
            Ok(None)
        }
    }

    #[derive(Default)]
    struct RecordingCache {
        set_calls: AtomicUsize,
        clear_calls: AtomicUsize,
    }

    impl CacheTrait for RecordingCache {
        fn set_bytes(&self, _key: String, _value: Vec<u8>) -> Result<(), CacheError> {
            self.set_calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }

        fn get_bytes(&self, _key: String) -> Result<Option<Vec<u8>>, CacheError> {
            Ok(None)
        }

        fn clear(&self, _key: String) -> Result<(), CacheError> {
            self.clear_calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
    }

    #[derive(Default)]
    struct MemSnapshotStore {
        map: Mutex<HashMap<(String, String), SnapshotRow>>,
    }

    impl SnapshotStoreTrait for MemSnapshotStore {
        fn init_schema(&self) -> Result<()> {
            Ok(())
        }
        fn load(&self, aggregate_type: &str, aggregate_id: &str) -> Result<Option<SnapshotRow>> {
            Ok(self
                .map
                .lock()
                .unwrap()
                .get(&(aggregate_type.to_string(), aggregate_id.to_string()))
                .cloned())
        }
        fn save(
            &self,
            aggregate_type: &str,
            aggregate_id: &str,
            version: i64,
            state: &str,
        ) -> Result<()> {
            self.map.lock().unwrap().insert(
                (aggregate_type.to_string(), aggregate_id.to_string()),
                SnapshotRow {
                    version,
                    state: state.to_string(),
                },
            );
            Ok(())
        }
        fn delete(&self, aggregate_type: &str, aggregate_id: &str) -> Result<()> {
            self.map
                .lock()
                .unwrap()
                .remove(&(aggregate_type.to_string(), aggregate_id.to_string()));
            Ok(())
        }
    }

    fn increment(repo: &SnapshottingAggregateRepository<Counter>, id: &str) {
        let events = vec![Incremented {
            id: id.to_string(),
            by: 1,
        }];
        let state = repo.load(id).unwrap();
        let updated = apply_events(state, &events).unwrap();
        repo.save(&updated, &events, "u".to_string()).unwrap();
    }

    #[test]
    fn full_replay_when_no_snapshot_yet() {
        let es: Rc<dyn EventStoreTrait> = Rc::new(MemEventStore::new());
        let ss: Rc<dyn SnapshotStoreTrait> = Rc::new(MemSnapshotStore::default());
        let repo = SnapshottingAggregateRepository::<Counter>::new(es, ss.clone());

        for _ in 0..5 {
            increment(&repo, "c1");
        }

        assert_eq!(repo.load("c1").unwrap().unwrap().total, 5);
        assert!(ss.load("counter", "c1").unwrap().is_none());
    }

    #[test]
    fn snapshots_after_threshold_then_loads_snapshot_plus_tail() {
        let es: Rc<dyn EventStoreTrait> = Rc::new(MemEventStore::new());
        let ss: Rc<dyn SnapshotStoreTrait> = Rc::new(MemSnapshotStore::default());
        let repo = SnapshottingAggregateRepository::<Counter>::new(es, ss.clone());

        for _ in 0..20 {
            increment(&repo, "c1");
        }

        let snapshot = ss.load("counter", "c1").unwrap().unwrap();
        assert_eq!(snapshot.version, SNAPSHOT_AFTER_EVENTS as i64);
        let snapped: Counter = serde_json::from_str(&snapshot.state).unwrap();
        assert_eq!(snapped.total, SNAPSHOT_AFTER_EVENTS as i64);

        assert_eq!(repo.load("c1").unwrap().unwrap().total, 20);
    }

    #[test]
    fn successful_cached_save_writes_once_without_clearing() {
        let event_store = Rc::new(MemEventStore::new());
        let cache = Rc::new(RecordingCache::default());
        let repo = CachedAggregateRepository::<Counter>::new(event_store, cache.clone());
        let events = vec![Incremented {
            id: "c1".to_string(),
            by: 1,
        }];
        let aggregate = Counter {
            id: "c1".to_string(),
            total: 1,
        };

        repo.save(&aggregate, &events, "u".to_string()).unwrap();

        assert_eq!(cache.set_calls.load(Ordering::Relaxed), 1);
        assert_eq!(cache.clear_calls.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn partial_append_failure_clears_the_cached_aggregate() {
        let event_store = Rc::new(FailingEventStore {
            append_calls: AtomicUsize::new(0),
            fail_on_call: 2,
        });
        let cache = Rc::new(RecordingCache::default());
        let repo = CachedAggregateRepository::<Counter>::new(event_store, cache.clone());
        let events = vec![
            Incremented {
                id: "c1".to_string(),
                by: 1,
            },
            Incremented {
                id: "c1".to_string(),
                by: 1,
            },
        ];
        let aggregate = Counter {
            id: "c1".to_string(),
            total: 2,
        };

        assert!(repo.save(&aggregate, &events, "u".to_string()).is_err());
        assert_eq!(cache.set_calls.load(Ordering::Relaxed), 0);
        assert_eq!(cache.clear_calls.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn serialization_failure_does_not_append_or_clear_the_valid_cache() {
        let event_store = Rc::new(MemEventStore::new());
        let cache = Rc::new(RecordingCache::default());
        let repo =
            CachedAggregateRepository::<FallibleCounter>::new(event_store.clone(), cache.clone());
        let events = vec![
            FallibleIncremented {
                id: "c1".to_string(),
                by: 1,
                failing: false,
            },
            FallibleIncremented {
                id: "c1".to_string(),
                by: 1,
                failing: true,
            },
        ];
        let aggregate = FallibleCounter {
            id: "c1".to_string(),
            total: 2,
        };

        assert!(repo.save(&aggregate, &events, "u".to_string()).is_err());
        assert!(event_store.rows.lock().unwrap().is_empty());
        assert_eq!(cache.set_calls.load(Ordering::Relaxed), 0);
        assert_eq!(cache.clear_calls.load(Ordering::Relaxed), 0);
    }
}
