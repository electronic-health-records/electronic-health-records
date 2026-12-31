// Where sessions live (OS-8). `SessionStore` (session.ts) holds the policy: idle and absolute
// expiry, fresh ids, single-use login attempts. A backend only stores and fetches.
import { open, seal, storageKey } from "./session-crypto.js";
import type { LoginAttempt, Session } from "./session.js";

export interface SessionBackend {
  getSession(id: string): Promise<Session | null>;
  /** Stores or replaces. `ttlSeconds` is how long the record may live without another write. */
  putSession(session: Session, ttlSeconds: number): Promise<void>;
  /**
   * Atomic read, change and write: a write another request or replica makes in between is never undone, and
   * a session that is gone is never put back. `change` alters the session in place and says whether to
   * write it; it may run more than once. Returns the session as it now is, or null when there is none.
   */
  updateSession(
    id: string,
    change: (s: Session) => boolean,
    ttlSeconds: (s: Session) => number,
  ): Promise<Session | null>;
  deleteSession(id: string): Promise<Session | null>;
  /** Atomic: true when `holder` now has the session's refresh lock, for at most `ttlSeconds`. */
  lockRefresh(id: string, holder: string, ttlSeconds: number): Promise<boolean>;
  /** Gives the lock back, if `holder` still has it. */
  unlockRefresh(id: string, holder: string): Promise<void>;
  /** The number of live sessions, or null when the backend does not count them. */
  countSessions(): Promise<number | null>;
  putAttempt(
    id: string,
    attempt: LoginAttempt,
    ttlSeconds: number,
  ): Promise<void>;
  /** Atomic: of several callers (several replicas) exactly one gets the attempt. */
  takeAttempt(id: string): Promise<LoginAttempt | null>;
  /** Drop what has expired (memory only). */
  sweep(
    isLive: (s: Session) => boolean,
    attemptLive: (a: LoginAttempt) => boolean,
  ): void;
}

/** In this process only: a restart signs everyone out, and replicas do not share it. */
export class MemoryBackend implements SessionBackend {
  private sessions = new Map<string, Session>();
  private attempts = new Map<string, LoginAttempt>();

  async getSession(id: string) {
    return this.sessions.get(id) ?? null;
  }
  async putSession(session: Session) {
    this.sessions.set(session.id, session);
  }
  async updateSession(id: string, change: (s: Session) => boolean) {
    const s = this.sessions.get(id) ?? null;
    if (s) change(s); // the one copy there is
    return s;
  }
  async lockRefresh() {
    return true; // `Auth` already shares one refresh per session within a process
  }
  async unlockRefresh() {}
  async deleteSession(id: string) {
    const s = this.sessions.get(id) ?? null;
    this.sessions.delete(id);
    return s;
  }
  async countSessions() {
    return this.sessions.size;
  }
  async putAttempt(id: string, attempt: LoginAttempt) {
    this.attempts.set(id, attempt);
  }
  async takeAttempt(id: string) {
    const a = this.attempts.get(id) ?? null;
    this.attempts.delete(id);
    return a;
  }
  attemptCount(): number {
    return this.attempts.size;
  }
  /** A `Map` keeps the order things were put in, so its first key is the oldest. */
  dropOldestAttempt() {
    const [oldest] = this.attempts.keys();
    if (oldest !== undefined) this.attempts.delete(oldest);
  }
  sweep(
    isLive: (s: Session) => boolean,
    attemptLive: (a: LoginAttempt) => boolean,
  ) {
    for (const [id, s] of this.sessions)
      if (!isLive(s)) this.sessions.delete(id);
    for (const [id, a] of this.attempts)
      if (!attemptLive(a)) this.attempts.delete(id);
  }
}

/** The few Redis operations used. `auth-instance.ts` makes them from node-redis's client. */
export interface RedisLike {
  get(key: string): Promise<string | null>;
  /** With `NX`, only when the key is absent; null when it was not set. */
  set(
    key: string,
    value: string,
    options: { EX: number; NX?: true },
  ): Promise<unknown>;
  getDel(key: string): Promise<string | null>;
  /** Atomic: replaces the value only while it is still `expected`; true when it did. */
  compareAndSet(
    key: string,
    expected: string,
    value: string,
    options: { EX: number },
  ): Promise<boolean>;
  /** Atomic: deletes the key only while its value is still `expected`. */
  compareAndDelete(key: string, expected: string): Promise<void>;
}

/** Each lost round means another request wrote, and a request writes its activity once a second at most. */
const UPDATE_TRIES = 50;

const REFRESH_PREFIX = "ehr:ui:refresh:";
const SESSION_PREFIX = "ehr:ui:session:";
const ATTEMPT_PREFIX = "ehr:ui:login:";

/**
 * Shared by every UI replica. Records are encrypted (AES-256-GCM, bound to the key) and keyed by a
 * hash of the id, so the Redis holds no token and no value that works as a cookie. Expiry is the
 * Redis TTL. Sessions are not counted: the cap that protects memory is the deployer's `maxmemory`.
 */
export class RedisBackend implements SessionBackend {
  constructor(
    private redis: RedisLike,
    private key: Buffer,
  ) {}

  async getSession(id: string) {
    const k = storageKey(SESSION_PREFIX, id);
    const sealed = await this.redis.get(k);
    if (!sealed) return null;
    const text = open(this.key, k, sealed);
    return text ? (JSON.parse(text) as Session) : null;
  }
  async putSession(session: Session, ttlSeconds: number) {
    const k = storageKey(SESSION_PREFIX, session.id);
    await this.redis.set(k, seal(this.key, k, JSON.stringify(session)), {
      EX: Math.max(1, Math.ceil(ttlSeconds)),
    });
  }
  async updateSession(
    id: string,
    change: (s: Session) => boolean,
    ttlSeconds: (s: Session) => number,
  ) {
    const k = storageKey(SESSION_PREFIX, id);
    for (let i = 0; i < UPDATE_TRIES; i++) {
      const sealed = await this.redis.get(k);
      const text = sealed && open(this.key, k, sealed);
      if (!text) return null;
      const session = JSON.parse(text) as Session;
      if (!change(session)) return session;
      // Every sealed record differs (a fresh IV), so an unchanged one means nobody wrote in between.
      const next = seal(this.key, k, JSON.stringify(session));
      const EX = Math.max(1, Math.ceil(ttlSeconds(session)));
      if (await this.redis.compareAndSet(k, sealed, next, { EX }))
        return session;
    }
    throw new Error("the session is being written by too many requests");
  }
  async lockRefresh(id: string, holder: string, ttlSeconds: number) {
    const k = storageKey(REFRESH_PREFIX, id);
    const options = { EX: ttlSeconds, NX: true } as const;
    return (await this.redis.set(k, holder, options)) !== null;
  }
  async unlockRefresh(id: string, holder: string) {
    await this.redis.compareAndDelete(storageKey(REFRESH_PREFIX, id), holder);
  }
  async deleteSession(id: string) {
    const k = storageKey(SESSION_PREFIX, id);
    const sealed = await this.redis.getDel(k);
    if (!sealed) return null;
    const text = open(this.key, k, sealed);
    return text ? (JSON.parse(text) as Session) : null;
  }
  async countSessions() {
    return null;
  }
  async putAttempt(id: string, attempt: LoginAttempt, ttlSeconds: number) {
    const k = storageKey(ATTEMPT_PREFIX, id);
    await this.redis.set(k, seal(this.key, k, JSON.stringify(attempt)), {
      EX: Math.max(1, Math.ceil(ttlSeconds)),
    });
  }
  async takeAttempt(id: string) {
    const k = storageKey(ATTEMPT_PREFIX, id);
    const sealed = await this.redis.getDel(k); // atomic: one replica wins
    if (!sealed) return null;
    const text = open(this.key, k, sealed);
    return text ? (JSON.parse(text) as LoginAttempt) : null;
  }
  sweep() {
    // Redis expires its own keys.
  }
}
