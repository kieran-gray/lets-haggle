use std::rc::Rc;

use anyhow::{Context, Result};
use lets_haggle_event_sourcing_rs::{
    AggregateRepositoryTrait, CacheTrait, CachedAggregateRepository, EventStoreTrait,
};
use worker::{Env, State};

use crate::{
    haggle_session::{
        websocket::service::SessionWebSocketService,
        write_side::{
            application::HaggleSessionCommandProcessor,
            domain::haggle_session::HaggleSession,
            infrastructure::{SqlCache, SqlEventStore},
            process_manager::{EffectLedger, ProcessManager, SessionEffectExecutor},
        },
    },
    schema::ensure_schema,
};

const SCHEMA_VERSION: i64 = 1;

fn initialize_schema(state: &State) -> Result<()> {
    let sql = state.storage().sql();
    SqlEventStore::create(sql.clone()).init_schema()?;
    SqlCache::new(sql.clone())
        .init_schema()
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    EffectLedger::create(sql).init_schema()?;
    Ok(())
}

pub struct WriteModel {
    pub command_processor: HaggleSessionCommandProcessor,
    pub websocket_service: SessionWebSocketService,
}

pub struct ReadModel {
    pub aggregate_repository: Rc<dyn AggregateRepositoryTrait<HaggleSession>>,
}

pub struct ProcessManagement {
    pub process_manager: ProcessManager<SessionEffectExecutor>,
}

pub struct HaggleSessionServices {
    write_model: WriteModel,
    read_model: ReadModel,
    process_management: ProcessManagement,
}

impl HaggleSessionServices {
    pub fn from_worker_state(state: &State, env: &Env) -> Result<Self> {
        let sql = state.storage().sql();
        ensure_schema(&sql, SCHEMA_VERSION, || initialize_schema(state))
            .context("Haggle session schema initialization could not complete")?;
        let event_store: Rc<dyn EventStoreTrait> = Rc::new(SqlEventStore::create(sql.clone()));
        let cache: Rc<dyn CacheTrait> = Rc::new(SqlCache::new(sql.clone()));
        let aggregate_repository: Rc<dyn AggregateRepositoryTrait<HaggleSession>> =
            Rc::new(CachedAggregateRepository::new(event_store.clone(), cache));
        let organisation_namespace = env
            .durable_object("ORGANISATION")
            .context("Missing binding ORGANISATION")?;
        let notification_queue = env
            .queue("HAGGLE_NOTIFICATION_QUEUE")
            .context("Missing HAGGLE_NOTIFICATION_QUEUE binding")?;
        let commerce_queue = env
            .queue("HAGGLE_COMMERCE_QUEUE")
            .context("Missing HAGGLE_COMMERCE_QUEUE binding")?;

        Ok(Self {
            write_model: WriteModel {
                command_processor: HaggleSessionCommandProcessor::new(aggregate_repository.clone()),
                websocket_service: SessionWebSocketService,
            },
            read_model: ReadModel {
                aggregate_repository,
            },
            process_management: ProcessManagement {
                process_manager: ProcessManager::new(
                    EffectLedger::create(sql),
                    SessionEffectExecutor::new(
                        organisation_namespace,
                        notification_queue,
                        commerce_queue,
                    ),
                    event_store,
                    100,
                    6,
                ),
            },
        })
    }

    pub fn write_model(&self) -> &WriteModel {
        &self.write_model
    }

    pub fn read_model(&self) -> &ReadModel {
        &self.read_model
    }

    pub fn process_management(&self) -> &ProcessManagement {
        &self.process_management
    }
}
