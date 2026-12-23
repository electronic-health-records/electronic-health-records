import type { RedisLike } from "../../src/lib/session-backends";

export type FakeData = Map<string, { value: string; expires: number }>;

/**
 * An in-memory stand-in for Redis that honours EX against a fake clock. Each operation is atomic, as in
 * Redis: no `await` between its read and its write.
 */
export function fakeRedis(
  clock: { t: number },
  data: FakeData = new Map(),
): { redis: RedisLike; data: FakeData } {
  const live = (key: string) => {
    const e = data.get(key);
    return !e || e.expires <= clock.t ? null : e.value;
  };
  const redis: RedisLike = {
    async get(key) {
      return live(key);
    },
    async set(key, value, { EX, NX }) {
      if (NX && live(key) !== null) return null;
      data.set(key, { value, expires: clock.t + EX });
      return "OK";
    },
    async getDel(key) {
      const value = live(key);
      data.delete(key);
      return value;
    },
    async compareAndSet(key, expected, value, { EX }) {
      if (live(key) !== expected) return false;
      data.set(key, { value, expires: clock.t + EX });
      return true;
    },
    async compareAndDelete(key, expected) {
      if (live(key) === expected) data.delete(key);
    },
  };
  return { redis, data };
}
