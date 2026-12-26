// @vitest-environment node
import { describe, expect, it } from "vitest";
import {
  closedBy,
  commonProblem,
  KEY_REUSED,
  NOT_VIEWABLE,
  SECOND_FACTOR,
} from "../../src/lib/api";

describe("commonProblem", () => {
  it("names a key sent again with a different form, and only that 422 (HO-6)", () => {
    expect(commonProblem(422, { code: KEY_REUSED })).toBe("keyReused");
    expect(commonProblem(422, { errors: ["offered is required"] })).toBeNull();
    expect(commonProblem(422, { code: "unprocessable_entity" })).toBeNull();
    expect(commonProblem(422, null)).toBeNull();
    expect(commonProblem(422)).toBeNull();
    expect(commonProblem(409, { code: KEY_REUSED })).toBeNull();
  });

  it("tells a half-finished sign-in from a role that does not allow it (UR-6)", () => {
    expect(commonProblem(403, { code: SECOND_FACTOR })).toBe("secondFactor");
    expect(commonProblem(403, { code: "forbidden" })).toBe("forbidden");
    expect(commonProblem(401, { code: SECOND_FACTOR })).toBe("signInRequired");
  });

  it("tells a record that cannot be viewed from a role that does not allow it (OQ-FH2)", () => {
    expect(commonProblem(403, { code: NOT_VIEWABLE })).toBe("notViewable");
    expect(commonProblem(404, { code: NOT_VIEWABLE })).toBeNull();
    expect(closedBy(403, { code: NOT_VIEWABLE, may_write: true })).toEqual({
      may_write: true,
      not_viewable: true,
    });
    expect(closedBy(403, {})).toEqual({});
    expect(closedBy(200, { code: NOT_VIEWABLE })).toEqual({});
  });

  it("keeps the statuses every page treats alike", () => {
    expect(commonProblem(401)).toBe("signInRequired");
    expect(commonProblem(403)).toBe("forbidden");
    expect(commonProblem(429)).toBe("rateLimited");
    expect(commonProblem(0)).toBe("error");
    expect(commonProblem(503)).toBe("error");
    expect(commonProblem(200)).toBeNull();
  });
});
