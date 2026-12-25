export interface AuthSessionResponse {
  /** Null when the account is made but no session could be opened. */
  access_token: string | null;
  /** The account was about to be deleted, and this login kept it. */
  kept?: boolean;
}

export interface MessageResponse {
  message: string;
}
