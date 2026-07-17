use serde::{Deserialize, Serialize};

use crate::{
    commands::{
        haggle_session::HaggleSessionCommand, offer::OfferCommand,
        session_request::SessionRequestCommand, stripe_catalog::StripeCatalogCommand,
        stripe_connection::StripeConnectionCommand,
    },
    routing::DoTarget,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ApiCommand {
    HaggleSession(HaggleSessionCommand),
    Offer(OfferCommand),
    SessionRequest(SessionRequestCommand),
    StripeCatalog(StripeCatalogCommand),
    StripeConnection(StripeConnectionCommand),
}

impl ApiCommand {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::HaggleSession(command) => command.organisation_id(),
            Self::Offer(command) => command.organisation_id(),
            Self::SessionRequest(command) => command.organisation_id(),
            Self::StripeCatalog(command) => command.organisation_id(),
            Self::StripeConnection(command) => command.organisation_id(),
        }
    }

    pub fn routing_key(&self) -> String {
        match self {
            Self::HaggleSession(command) => command.routing_key(),
            Self::Offer(command) => command.routing_key(),
            Self::SessionRequest(command) => command.routing_key(),
            Self::StripeCatalog(command) => command.routing_key(),
            Self::StripeConnection(command) => command.routing_key(),
        }
    }

    pub fn do_target(&self) -> DoTarget {
        match self {
            Self::HaggleSession(command) => command.do_target(),
            Self::Offer(command) => command.do_target(),
            Self::SessionRequest(command) => command.do_target(),
            Self::StripeCatalog(command) => command.do_target(),
            Self::StripeConnection(command) => command.do_target(),
        }
    }
}
