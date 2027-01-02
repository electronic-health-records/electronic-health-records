import { fail } from "@sveltejs/kit";
import { CDS_API_URL } from "$app/env/private";
import { parseForm, type News2 } from "#lib/news2.js";
import { call, type Knowledge } from "#lib/service.js";
import type { Actions } from "./$types";

export const actions: Actions = {
  default: async ({ request }) => {
    const { values, observations, invalid } = parseForm(
      await request.formData(),
    );
    if (invalid.length > 0)
      return fail(400, { values, invalid, result: null, unavailable: false });
    const result = await call<News2>(CDS_API_URL, "/api/news2", observations);
    if (result === null)
      return fail(502, { values, invalid, result, unavailable: true });
    // The score is shown with what it does not cover and where it is from; when those cannot be read, that is said.
    const knowledge = await call<Knowledge[]>(CDS_API_URL, "/api/knowledge");
    const source =
      (Array.isArray(knowledge) &&
        knowledge.find((k) => k.id === "news2")?.source) ||
      null;
    return { values, invalid, result, unavailable: false, source };
  },
};
