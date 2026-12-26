export interface AuthUser {
  id: number;
  username: string;
  email: string;
  roleId: number;
  roleName: string;
}

const STORED = 'auth-store';

function readToken(token: string): AuthUser | null {
  try {
    const { user_id, username, email, role_id, role_name } = JSON.parse(atob(token.split('.')[1])) as Record<string, unknown>;
    if (
      typeof user_id !== 'number' || typeof username !== 'string' || typeof email !== 'string' ||
      typeof role_id !== 'number' || typeof role_name !== 'string'
    ) return null;
    return { id: user_id, username, email, roleId: role_id, roleName: role_name };
  } catch {
    return null;
  }
}

function storedUser(): AuthUser | null {
  try {
    return JSON.parse(localStorage.getItem(STORED) ?? 'null') as AuthUser | null;
  } catch {
    return null;
  }
}

/** Who is signed in. The access token stays in memory only, the session is a cookie that no script can read. */
class Auth {
  token = $state<string | null>(null);
  user = $state.raw<AuthUser | null>(storedUser());
  /** The server said whether someone is signed in. */
  initialized = $state(false);
  /** Logged out by the server, not by the person. */
  ended = $state(false);

  signIn(token: string) {
    this.token = token;
    this.user = readToken(token);
    this.initialized = true;
    this.ended = false;
    this.#store();
  }

  signOut(ended = false) {
    this.token = null;
    this.user = null;
    this.initialized = true;
    this.ended = ended;
    this.#store();
  }

  #store() {
    try {
      if (this.user) localStorage.setItem(STORED, JSON.stringify(this.user));
      else localStorage.removeItem(STORED);
    } catch {
      // Private windows can refuse storage. Signing in still works for this visit.
    }
  }
}

export const auth = new Auth();
