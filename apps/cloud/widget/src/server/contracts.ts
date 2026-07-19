export interface BootstrapGrant {
  offer_id: string;
  organisation_id: string;
  origin: string;
  config_version: number;
  nonce: string;
  expires_at: number;
}

export interface ParticipantClaims {
  session_id: string;
  organisation_id: string;
  participant_id: string;
  role: "customer";
  token_version: number;
  expires_at: number;
}

export interface ResumeConfirmationClaims {
  session_id: string;
  resume_secret_hash: string;
  nonce: string;
  expires_at: number;
}

export interface ResumeCustomerSessionResult {
  session_id: string;
  organisation_id: string;
  customer_participant_id: string;
  token_version: number;
}

export const GRANT_TTL_SECONDS = 300;
export const PARTICIPANT_TTL_SECONDS = 60 * 60;
export const RESUME_CONFIRM_TTL_SECONDS = 10 * 60;
