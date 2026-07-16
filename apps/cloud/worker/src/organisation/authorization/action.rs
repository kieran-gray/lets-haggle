use lets_haggle_cloud_core::OfferQuery;

#[derive(Debug, Clone)]
pub enum Action {
    Command,
    ManageOffers,
    Query(QueryAction),
}

#[derive(Debug, Clone)]
pub enum QueryAction {
    ListOffers,
    GetOffer,
    ListOwnerHaggles,
}

impl From<&OfferQuery> for QueryAction {
    fn from(query: &OfferQuery) -> Self {
        match query {
            OfferQuery::ListOffers { .. } => Self::ListOffers,
            OfferQuery::GetOffer { .. } => Self::GetOffer,
        }
    }
}
