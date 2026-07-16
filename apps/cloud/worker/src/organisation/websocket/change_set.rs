use std::collections::BTreeSet;

use lets_haggle_cloud_core::{ApiQuery, HaggleSessionQuery, OfferQuery};

use crate::organisation::domain_event::DomainEvent;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ReadModelChangeSet {
    offers: bool,
    offer_details: BTreeSet<String>,
    owner_haggles: bool,
}

impl ReadModelChangeSet {
    pub fn record(&mut self, event: &DomainEvent) {
        match event {
            DomainEvent::Offer(event) => {
                self.offers = true;
                self.offer_details.insert(event.offer_id().to_string());
            }
            DomainEvent::SessionRequest(_) => self.owner_haggles = true,
        }
    }

    pub fn affects(&self, query: &ApiQuery) -> bool {
        match query {
            ApiQuery::Offer(OfferQuery::ListOffers { .. }) => self.offers,
            ApiQuery::Offer(OfferQuery::GetOffer { offer_id, .. }) => {
                self.offer_details.contains(offer_id)
            }
            ApiQuery::HaggleSession(HaggleSessionQuery::ListOwnerHaggles { .. }) => {
                self.owner_haggles
            }
            ApiQuery::HaggleSession(_) => false,
        }
    }
}
