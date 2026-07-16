pub mod read_model;
pub mod sync_projector;
pub mod sync_repository;

pub use read_model::OfferReadModel;
pub use sync_projector::{OfferProjector, OfferRepositoryTrait};
pub use sync_repository::SqlOfferRepository;
