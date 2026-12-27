const STORAGE_KEY = "session";

export interface Session {
  token: string;
  expiresAt?: string;
}

export function getSession(): Session | null {
  const raw = localStorage.getItem(STORAGE_KEY);
  if (!raw)
    return null;
  let s: Session;
  try {
    s = JSON.parse(raw) as Session;
  }
  catch {
    clearSession();
    return null;
  }

  if (!s || typeof s.token !== "string" || !s.token) {
    clearSession();
    return null;
  }

  if (s.expiresAt && Date.parse(s.expiresAt) <= Date.now()) {
    clearSession();
    return null;
  }

  return s;
}

export function setSession(s: Session) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(s));
}

export function clearSession() {
  localStorage.removeItem(STORAGE_KEY);
}
