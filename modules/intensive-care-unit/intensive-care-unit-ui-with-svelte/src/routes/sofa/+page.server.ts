import { fail } from "@sveltejs/kit";
import { ICU_API_URL } from "$app/env/private";
import { parseSofa, type Sofa } from "#lib/icu.js";
import { call } from "#lib/service.js";
import type { Actions } from "./$types";

export const actions: Actions = {
  default: async ({ request }) => {
    const { values, body, invalid } = parseSofa(await request.formData());
    if (invalid.length > 0)
      return fail(400, { values, invalid, result: null, unavailable: false });
    const result = await call<Sofa>(ICU_API_URL, "/api/sofa", body);
    if (result === null)
      return fail(502, { values, invalid, result, unavailable: true });
    return { values, invalid, result, unavailable: false };
  },
};
