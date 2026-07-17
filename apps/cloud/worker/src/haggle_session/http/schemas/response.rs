use worker::Response;

use crate::haggle_session::write_side::domain::haggle_session::HaggleSession;

pub struct RouteOutcome {
    pub response: Response,
    pub triggers_work: bool,
    pub session_id: Option<String>,
    pub snapshot: Option<HaggleSession>,
}

impl RouteOutcome {
    pub fn response(response: Response) -> Self {
        Self {
            response,
            triggers_work: false,
            session_id: None,
            snapshot: None,
        }
    }

    pub fn work(response: Response, snapshot: HaggleSession) -> Self {
        Self {
            response,
            triggers_work: true,
            session_id: None,
            snapshot: Some(snapshot),
        }
    }
}
