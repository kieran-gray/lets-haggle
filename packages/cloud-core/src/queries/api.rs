use serde::{Deserialize, Serialize};

use crate::{
    queries::{
        haggle_session::HaggleSessionQuery, offer::OfferQuery, stripe_catalog::StripeCatalogQuery,
        stripe_connection::StripeConnectionQuery,
    },
    routing::DoTarget,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ApiQuery {
    HaggleSession(HaggleSessionQuery),
    Offer(OfferQuery),
    StripeCatalog(StripeCatalogQuery),
    StripeConnection(StripeConnectionQuery),
}

impl ApiQuery {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::HaggleSession(query) => query.organisation_id(),
            Self::Offer(query) => query.organisation_id(),
            Self::StripeCatalog(query) => query.organisation_id(),
            Self::StripeConnection(query) => query.organisation_id(),
        }
    }

    pub fn routing_key(&self) -> String {
        match self {
            Self::HaggleSession(query) => query.routing_key(),
            Self::Offer(query) => query.routing_key(),
            Self::StripeCatalog(query) => query.routing_key(),
            Self::StripeConnection(query) => query.routing_key(),
        }
    }

    pub fn do_target(&self) -> DoTarget {
        match self {
            Self::HaggleSession(query) => query.do_target(),
            Self::Offer(query) => query.do_target(),
            Self::StripeCatalog(query) => query.do_target(),
            Self::StripeConnection(query) => query.do_target(),
        }
    }
}
