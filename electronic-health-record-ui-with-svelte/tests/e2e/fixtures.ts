import { defaultAnswer } from "./default-stubs";
import { expect, test as hydrated } from "./hydrated";

// The browser tests with no server behind them. A test against a real stack imports ./hydrated instead.
export const test = hydrated.extend({
  // A context's routes give way to a page's, so a test's own `page.route` answers first. What no test answers gets the
  // empty chart's answer, or is noted and fails the test: no call is left to reach a server.
  context: async ({ context }, use) => {
    const unstubbed: string[] = [];
    await context.route("**/api/proxy/**", (route) => {
      const method = route.request().method();
      const { pathname, search } = new URL(route.request().url());
      const answer = defaultAnswer(method, pathname);
      if (answer) return route.fulfill(answer);
      unstubbed.push(`${method} ${pathname}${search}`);
      return route.fulfill({ status: 501, json: { error: "not stubbed" } });
    });
    await use(context);
    expect(unstubbed, "calls that no stub answered").toEqual([]);
  },
});
export { expect };
