use lets_haggle_cloud_core::{OfferQuery, StripeCatalogQuery, StripeConnectionQuery};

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
    GetOfferWorkbench,
    ListOwnerHaggles,
    ListStripeConnections,
    GetStripeConnection,
    GetStripeCatalog,
    ResolveStripeConnectionForIntegration,
}

impl From<&StripeCatalogQuery> for QueryAction {
    fn from(query: &StripeCatalogQuery) -> Self {
        match query {
            StripeCatalogQuery::GetStripeCatalog { .. } => Self::GetStripeCatalog,
        }
    }
}

impl From<&StripeConnectionQuery> for QueryAction {
    fn from(query: &StripeConnectionQuery) -> Self {
        match query {
            StripeConnectionQuery::ListStripeConnections { .. } => Self::ListStripeConnections,
            StripeConnectionQuery::GetStripeConnection { .. } => Self::GetStripeConnection,
            StripeConnectionQuery::ResolveStripeConnectionForIntegration { .. } => {
                Self::ResolveStripeConnectionForIntegration
            }
        }
    }
}

impl From<&OfferQuery> for QueryAction {
    fn from(query: &OfferQuery) -> Self {
        match query {
            OfferQuery::ListOffers { .. } => Self::ListOffers,
            OfferQuery::GetOffer { .. } => Self::GetOffer,
            OfferQuery::GetOfferWorkbench { .. } => Self::GetOfferWorkbench,
        }
    }
}
