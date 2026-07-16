use std::rc::Rc;

use anyhow::{Context, Result};
use lets_haggle_event_sourcing_rs::{
    AggregateRepositoryTrait, CacheTrait, CachedAggregateRepository, CheckpointRepository,
    EventStoreTrait, SyncProjectionProcessor, SyncProjector,
};
use lets_haggle_workers_shared::ConfigTrait;
use worker::{Env, SqlStorage, State};

use crate::{
    organisation::{
        domain_event::DomainEvent,
        read_side::{
            checkpoint_repository::SqlCheckpointRepository,
            read_models::{
                offers::{OfferProjector, SqlOfferRepository},
                owner_haggles::{OwnerHagglesProjector, SqlOwnerHagglesRepository},
            },
        },
        setup::config::Config,
        websocket::{service::WebSocketService, subscription_publisher::SubscriptionEventReader},
        write_side::{
            application::{OfferCommandProcessor, SessionRequestCommandProcessor},
            domain::{offer::Offer, session_request::SessionRequest},
            infrastructure::{SqlCache, SqlEventStore},
            process_manager::{EffectLedger, ProcessManager, SessionEffectExecutor},
        },
    },
    schema::ensure_schema,
};

const SCHEMA_VERSION: i64 = 7;

fn initialize_schema(sql: &SqlStorage) -> Result<()> {
    SqlEventStore::create(sql.clone()).init_schema()?;
    SqlCache::new(sql.clone())
        .init_schema()
        .map_err(|error| anyhow::anyhow!("Cache initialization failed: {error}"))?;
    SqlCheckpointRepository::create(sql.clone()).init_schema()?;
    SqlOfferRepository::create(sql.clone()).init_schema()?;
    SqlOwnerHagglesRepository::create(sql.clone()).init_schema()?;
    EffectLedger::create(sql.clone()).init_schema()?;
    sql.exec("DROP INDEX IF EXISTS idx_checkpoints_status", None)?;
    sql.exec("PRAGMA optimize", None)?;
    Ok(())
}

pub struct WriteModel {
    pub offer_command_processor: OfferCommandProcessor,
    pub session_request_command_processor: SessionRequestCommandProcessor,
    pub websocket_service: WebSocketService,
}

pub struct ReadModel {
    pub offer_aggregate_repository: Rc<dyn AggregateRepositoryTrait<Offer>>,
    pub offer_repository: SqlOfferRepository,
    pub owner_haggles_repository: SqlOwnerHagglesRepository,
}

pub struct AlarmProcessors {
    pub sync_projection_processor: SyncProjectionProcessor<DomainEvent>,
    pub subscription_event_reader: SubscriptionEventReader,
}

pub struct ProcessManagement {
    pub process_manager: ProcessManager<SessionEffectExecutor>,
}

pub struct OrganisationServices {
    write_model: WriteModel,
    read_model: ReadModel,
    alarm_processors: AlarmProcessors,
    process_management: ProcessManagement,
}

impl OrganisationServices {
    pub fn from_worker_state(state: &State, env: &Env) -> Result<Self> {
        let config = Config::from_env(env)?;
        let sql = state.storage().sql();
        ensure_schema(&sql, SCHEMA_VERSION, || initialize_schema(&sql))
            .context("Schema initialization failed")?;

        let event_store: Rc<dyn EventStoreTrait> = Rc::new(SqlEventStore::create(sql.clone()));
        let cache: Rc<dyn CacheTrait> = Rc::new(SqlCache::new(sql.clone()));
        let offer_repository: Rc<dyn AggregateRepositoryTrait<Offer>> = Rc::new(
            CachedAggregateRepository::new(event_store.clone(), cache.clone()),
        );
        let session_request_repository: Rc<dyn AggregateRepositoryTrait<SessionRequest>> =
            Rc::new(CachedAggregateRepository::new(event_store.clone(), cache));

        let write_model = WriteModel {
            offer_command_processor: OfferCommandProcessor::new(offer_repository.clone()),
            session_request_command_processor: SessionRequestCommandProcessor::new(
                session_request_repository,
                offer_repository.clone(),
            ),
            websocket_service: WebSocketService::default(),
        };
        let read_model = ReadModel {
            offer_aggregate_repository: offer_repository,
            offer_repository: SqlOfferRepository::create(sql.clone()),
            owner_haggles_repository: SqlOwnerHagglesRepository::create(sql.clone()),
        };

        let checkpoint_repository = Box::new(SqlCheckpointRepository::create(sql.clone()));
        let projectors: Vec<Box<dyn SyncProjector<DomainEvent>>> = vec![
            Box::new(OfferProjector::create(Box::new(
                SqlOfferRepository::create(sql.clone()),
            ))),
            Box::new(OwnerHagglesProjector::create(Box::new(
                SqlOwnerHagglesRepository::create(sql.clone()),
            ))),
        ];
        let alarm_processors = AlarmProcessors {
            sync_projection_processor: SyncProjectionProcessor::create(
                event_store.clone(),
                checkpoint_repository,
                projectors,
                config.default_batch_size,
            ),
            subscription_event_reader: SubscriptionEventReader::new(
                event_store.clone(),
                config.default_batch_size,
            ),
        };

        let session_namespace = env
            .durable_object("HAGGLE_SESSION")
            .context("Missing binding HAGGLE_SESSION")?;
        let process_management = ProcessManagement {
            process_manager: ProcessManager::new(
                EffectLedger::create(sql),
                SessionEffectExecutor::new(session_namespace),
                event_store,
                config.default_batch_size,
                6,
            ),
        };
        Ok(Self {
            write_model,
            read_model,
            alarm_processors,
            process_management,
        })
    }

    pub fn write_model(&self) -> &WriteModel {
        &self.write_model
    }

    pub fn read_model(&self) -> &ReadModel {
        &self.read_model
    }

    pub fn alarm_processors(&self) -> &AlarmProcessors {
        &self.alarm_processors
    }

    pub fn process_management(&self) -> &ProcessManagement {
        &self.process_management
    }
}
