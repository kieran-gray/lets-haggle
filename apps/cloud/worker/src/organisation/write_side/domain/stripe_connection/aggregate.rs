use lets_haggle_cloud_core::{StripeConnectionState, StripeEnvironment};
use lets_haggle_event_sourcing_rs::Aggregate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    commands::StripeConnectionCommand,
    events::{
        StripeConnectionActivated, StripeConnectionAuthFailed, StripeConnectionDisconnected,
        StripeConnectionEvent, StripeConnectionInitiated,
    },
    exceptions::StripeConnectionDomainError,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripeConnection {
    stripe_connection_id: Uuid,
    organisation_id: String,
    environment: StripeEnvironment,
    state: StripeConnectionState,
    provider_config_key: Option<String>,
    nango_connection_id: Option<String>,
    stripe_account_id: Option<String>,
    display_name: Option<String>,
    last_error_code: Option<String>,
}

impl StripeConnection {
    pub fn stripe_connection_id(&self) -> Uuid {
        self.stripe_connection_id
    }

    pub fn organisation_id(&self) -> &str {
        &self.organisation_id
    }

    pub fn environment(&self) -> StripeEnvironment {
        self.environment
    }

    pub fn state(&self) -> StripeConnectionState {
        self.state
    }

    pub fn nango_connection_id(&self) -> Option<&str> {
        self.nango_connection_id.as_deref()
    }

    pub fn provider_config_key(&self) -> Option<&str> {
        self.provider_config_key.as_deref()
    }

    pub fn stripe_account_id(&self) -> Option<&str> {
        self.stripe_account_id.as_deref()
    }

    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    fn from_initiated(event: &StripeConnectionInitiated) -> Self {
        Self {
            stripe_connection_id: event.stripe_connection_id,
            organisation_id: event.organisation_id.clone(),
            environment: event.environment,
            state: StripeConnectionState::Pending,
            provider_config_key: None,
            nango_connection_id: None,
            stripe_account_id: None,
            display_name: None,
            last_error_code: None,
        }
    }
}

impl Aggregate for StripeConnection {
    const AGGREGATE_TYPE: &'static str = "stripe_connection";

    type Command = StripeConnectionCommand;
    type Error = StripeConnectionDomainError;
    type Event = StripeConnectionEvent;

    fn aggregate_id(&self) -> String {
        self.stripe_connection_id.to_string()
    }

    fn apply(&mut self, event: &Self::Event) {
        match event {
            Self::Event::StripeConnectionInitiated(event) => {
                let preserve_external_identity = self.state == StripeConnectionState::AuthError
                    && self.stripe_account_id.is_some();
                self.organisation_id.clone_from(&event.organisation_id);
                self.environment = event.environment;
                self.state = StripeConnectionState::Pending;
                if !preserve_external_identity {
                    self.provider_config_key = None;
                    self.nango_connection_id = None;
                    self.stripe_account_id = None;
                    self.display_name = None;
                }
                self.last_error_code = None;
            }
            Self::Event::StripeConnectionActivated(event) => {
                self.state = StripeConnectionState::Active;
                self.provider_config_key = Some(event.provider_config_key.clone());
                self.nango_connection_id = Some(event.nango_connection_id.clone());
                self.stripe_account_id = Some(event.stripe_account_id.clone());
                self.display_name = Some(event.display_name.clone());
                self.last_error_code = None;
            }
            Self::Event::StripeConnectionAuthFailed(event) => {
                self.state = StripeConnectionState::AuthError;
                self.last_error_code = Some(event.error_code.clone());
            }
            Self::Event::StripeConnectionDisconnected(_) => {
                self.state = StripeConnectionState::Disconnected;
            }
        }
    }

    fn handle_command(
        state: Option<&Self>,
        command: Self::Command,
    ) -> Result<Vec<Self::Event>, Self::Error> {
        match command {
            StripeConnectionCommand::Initiate {
                stripe_connection_id,
                organisation_id,
                environment,
            } => {
                if organisation_id.trim().is_empty() {
                    return Err(StripeConnectionDomainError::InvalidCommand(
                        "Organisation is required".to_string(),
                    ));
                }
                match state {
                    None => {}
                    Some(connection)
                        if connection.organisation_id != organisation_id
                            || connection.environment != environment =>
                    {
                        return Err(StripeConnectionDomainError::InvalidCommand(
                            "Stripe connection route does not match".to_string(),
                        ));
                    }
                    Some(connection) if connection.state == StripeConnectionState::Pending => {
                        return Ok(Vec::new());
                    }
                    Some(connection)
                        if matches!(
                            connection.state,
                            StripeConnectionState::AuthError | StripeConnectionState::Disconnected
                        ) => {}
                    Some(_) => return Err(StripeConnectionDomainError::AlreadyExists),
                }
                Ok(vec![Self::Event::StripeConnectionInitiated(
                    StripeConnectionInitiated {
                        stripe_connection_id,
                        organisation_id,
                        environment,
                    },
                )])
            }
            StripeConnectionCommand::Activate {
                stripe_connection_id,
                organisation_id,
                environment,
                provider_config_key,
                nango_connection_id,
                stripe_account_id,
                display_name,
            } => {
                let connection = exists(state)?;
                ensure_route(connection, &organisation_id)?;
                if connection.environment != environment {
                    return Err(StripeConnectionDomainError::InvalidCommand(
                        "Stripe environment does not match the connection".to_string(),
                    ));
                }
                if connection.state == StripeConnectionState::Disconnected {
                    return Err(StripeConnectionDomainError::NotFound);
                }
                validate_activation(
                    &provider_config_key,
                    &nango_connection_id,
                    &stripe_account_id,
                    &display_name,
                )?;
                if connection
                    .stripe_account_id
                    .as_deref()
                    .is_some_and(|account_id| account_id != stripe_account_id)
                {
                    return Err(StripeConnectionDomainError::AccountMismatch);
                }
                if connection.state == StripeConnectionState::Active
                    && connection.provider_config_key.as_deref()
                        == Some(provider_config_key.as_str())
                    && connection.nango_connection_id.as_deref()
                        == Some(nango_connection_id.as_str())
                    && connection.stripe_account_id.as_deref() == Some(stripe_account_id.as_str())
                    && connection.display_name.as_deref() == Some(display_name.as_str())
                {
                    return Ok(Vec::new());
                }
                Ok(vec![Self::Event::StripeConnectionActivated(
                    StripeConnectionActivated {
                        stripe_connection_id,
                        organisation_id,
                        environment,
                        provider_config_key,
                        nango_connection_id,
                        stripe_account_id,
                        display_name,
                    },
                )])
            }
            StripeConnectionCommand::Fail {
                stripe_connection_id,
                organisation_id,
                error_code,
            } => {
                let connection = exists(state)?;
                ensure_route(connection, &organisation_id)?;
                if connection.state == StripeConnectionState::Disconnected {
                    return Err(StripeConnectionDomainError::NotFound);
                }
                validate_error_code(&error_code)?;
                if connection.state == StripeConnectionState::AuthError
                    && connection.last_error_code.as_deref() == Some(error_code.as_str())
                {
                    return Ok(Vec::new());
                }
                Ok(vec![Self::Event::StripeConnectionAuthFailed(
                    StripeConnectionAuthFailed {
                        stripe_connection_id,
                        organisation_id,
                        error_code,
                    },
                )])
            }
            StripeConnectionCommand::Disconnect {
                stripe_connection_id,
                organisation_id,
            } => {
                let connection = exists(state)?;
                ensure_route(connection, &organisation_id)?;
                if connection.state == StripeConnectionState::Disconnected {
                    return Ok(Vec::new());
                }
                Ok(vec![Self::Event::StripeConnectionDisconnected(
                    StripeConnectionDisconnected {
                        stripe_connection_id,
                        organisation_id,
                        environment: connection.environment,
                        nango_connection_id: connection.nango_connection_id.clone(),
                        stripe_account_id: connection.stripe_account_id.clone(),
                    },
                )])
            }
        }
    }

    fn from_events(events: &[Self::Event]) -> Option<Self> {
        let mut state = None;
        for event in events {
            match (&mut state, event) {
                (None, StripeConnectionEvent::StripeConnectionInitiated(event)) => {
                    state = Some(Self::from_initiated(event));
                }
                (Some(connection), event @ StripeConnectionEvent::StripeConnectionInitiated(_))
                    if matches!(
                        connection.state,
                        StripeConnectionState::AuthError | StripeConnectionState::Disconnected
                    ) =>
                {
                    connection.apply(event);
                }
                (Some(_), StripeConnectionEvent::StripeConnectionInitiated(_)) | (None, _) => {
                    return None;
                }
                (Some(connection), event) => connection.apply(event),
            }
        }
        state
    }
}

fn exists(
    state: Option<&StripeConnection>,
) -> Result<&StripeConnection, StripeConnectionDomainError> {
    state.ok_or(StripeConnectionDomainError::NotFound)
}

fn ensure_route(
    connection: &StripeConnection,
    organisation_id: &str,
) -> Result<(), StripeConnectionDomainError> {
    if connection.organisation_id != organisation_id {
        return Err(StripeConnectionDomainError::NotFound);
    }
    Ok(())
}

fn validate_activation(
    provider_config_key: &str,
    nango_connection_id: &str,
    stripe_account_id: &str,
    display_name: &str,
) -> Result<(), StripeConnectionDomainError> {
    if !valid_provider_config_key(provider_config_key) {
        return Err(StripeConnectionDomainError::InvalidCommand(
            "Nango integration ID is not valid".to_string(),
        ));
    }
    if nango_connection_id.trim().is_empty() {
        return Err(StripeConnectionDomainError::InvalidCommand(
            "Nango connection ID is required".to_string(),
        ));
    }
    if !stripe_account_id.starts_with("acct_") || stripe_account_id.len() <= 5 {
        return Err(StripeConnectionDomainError::InvalidCommand(
            "Stripe account ID is not valid".to_string(),
        ));
    }
    if display_name.trim().is_empty() {
        return Err(StripeConnectionDomainError::InvalidCommand(
            "Stripe account display name is required".to_string(),
        ));
    }
    Ok(())
}

fn valid_provider_config_key(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn validate_error_code(error_code: &str) -> Result<(), StripeConnectionDomainError> {
    if error_code.is_empty()
        || error_code.len() > 64
        || !error_code
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(StripeConnectionDomainError::InvalidCommand(
            "Stripe connection error code is not valid".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lets_haggle_cloud_core::stripe_connection_aggregate_id;
    use lets_haggle_event_sourcing_rs::apply_events;

    fn id() -> Uuid {
        stripe_connection_aggregate_id("org", StripeEnvironment::Sandbox)
    }

    fn initiate() -> StripeConnectionCommand {
        StripeConnectionCommand::Initiate {
            stripe_connection_id: id(),
            organisation_id: "org".into(),
            environment: StripeEnvironment::Sandbox,
        }
    }

    fn activate(account_id: &str, nango_id: &str) -> StripeConnectionCommand {
        StripeConnectionCommand::Activate {
            stripe_connection_id: id(),
            organisation_id: "org".into(),
            environment: StripeEnvironment::Sandbox,
            provider_config_key: "stripe-app-sandbox".into(),
            nango_connection_id: nango_id.into(),
            stripe_account_id: account_id.into(),
            display_name: "Acme".into(),
        }
    }

    fn handle(
        state: Option<StripeConnection>,
        command: StripeConnectionCommand,
    ) -> (StripeConnection, Vec<StripeConnectionEvent>) {
        let events = StripeConnection::handle_command(state.as_ref(), command).unwrap();
        let updated = apply_events(state, &events).unwrap();
        (updated, events)
    }

    #[test]
    fn initiates_and_activates_a_sandbox_connection() {
        let (connection, _) = handle(None, initiate());
        assert_eq!(connection.state(), StripeConnectionState::Pending);
        let (connection, _) = handle(Some(connection), activate("acct_123", "nango-1"));
        assert_eq!(connection.state(), StripeConnectionState::Active);
        assert_eq!(connection.stripe_account_id(), Some("acct_123"));
        assert_eq!(connection.nango_connection_id(), Some("nango-1"));
    }

    #[test]
    fn duplicate_activation_is_idempotent() {
        let (connection, _) = handle(None, initiate());
        let (connection, _) = handle(Some(connection), activate("acct_123", "nango-1"));
        let events =
            StripeConnection::handle_command(Some(&connection), activate("acct_123", "nango-1"))
                .unwrap();
        assert!(events.is_empty());
    }

    #[test]
    fn reconnect_can_replace_nango_id_for_the_same_account() {
        let (connection, _) = handle(None, initiate());
        let (connection, _) = handle(Some(connection), activate("acct_123", "nango-1"));
        let (connection, events) = handle(Some(connection), activate("acct_123", "nango-2"));
        assert_eq!(events.len(), 1);
        assert_eq!(connection.nango_connection_id(), Some("nango-2"));
    }

    #[test]
    fn reconnect_rejects_a_different_account() {
        let (connection, _) = handle(None, initiate());
        let (connection, _) = handle(Some(connection), activate("acct_123", "nango-1"));
        let result =
            StripeConnection::handle_command(Some(&connection), activate("acct_other", "nango-2"));
        assert_eq!(result, Err(StripeConnectionDomainError::AccountMismatch));
    }

    #[test]
    fn auth_failure_can_be_retried_from_a_fresh_pending_state() {
        let (connection, _) = handle(None, initiate());
        let (connection, _) = handle(
            Some(connection),
            StripeConnectionCommand::Fail {
                stripe_connection_id: id(),
                organisation_id: "org".into(),
                error_code: "oauth_failed".into(),
            },
        );
        assert_eq!(connection.state(), StripeConnectionState::AuthError);
        let (connection, _) = handle(Some(connection), initiate());
        assert_eq!(connection.state(), StripeConnectionState::Pending);
    }

    #[test]
    fn reauthorization_cannot_replace_an_established_account() {
        let (connection, _) = handle(None, initiate());
        let (connection, _) = handle(Some(connection), activate("acct_123", "nango-1"));
        let (connection, _) = handle(
            Some(connection),
            StripeConnectionCommand::Fail {
                stripe_connection_id: id(),
                organisation_id: "org".into(),
                error_code: "oauth_expired".into(),
            },
        );
        let (connection, _) = handle(Some(connection), initiate());
        let result =
            StripeConnection::handle_command(Some(&connection), activate("acct_other", "nango-2"));
        assert_eq!(result, Err(StripeConnectionDomainError::AccountMismatch));
        assert_eq!(connection.stripe_account_id(), Some("acct_123"));
    }

    #[test]
    fn disconnect_preserves_external_identity_in_the_event() {
        let (connection, _) = handle(None, initiate());
        let (connection, _) = handle(Some(connection), activate("acct_123", "nango-1"));
        let (_, events) = handle(
            Some(connection),
            StripeConnectionCommand::Disconnect {
                stripe_connection_id: id(),
                organisation_id: "org".into(),
            },
        );
        assert!(matches!(
            &events[0],
            StripeConnectionEvent::StripeConnectionDisconnected(event)
                if event.nango_connection_id.as_deref() == Some("nango-1")
                    && event.stripe_account_id.as_deref() == Some("acct_123")
        ));
    }

    #[test]
    fn replay_rejects_an_event_stream_without_initiation() {
        let events = vec![StripeConnectionEvent::StripeConnectionAuthFailed(
            StripeConnectionAuthFailed {
                stripe_connection_id: id(),
                organisation_id: "org".into(),
                error_code: "oauth_failed".into(),
            },
        )];
        assert!(StripeConnection::from_events(&events).is_none());
    }
}
