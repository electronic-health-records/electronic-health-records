import { fail } from "@sveltejs/kit";
import { ICU_API_URL } from "$app/env/private";
import { parseCamIcu, type CamIcu } from "#lib/icu.js";
import { call } from "#lib/service.js";
import type { Actions } from "./$types";

export const actions: Actions = {
  default: async ({ request }) => {
    const { values, body, invalid } = parseCamIcu(await request.formData());
    if (invalid.length > 0)
      return fail(400, { values, invalid, result: null, unavailable: false });
    const result = await call<CamIcu>(ICU_API_URL, "/api/cam-icu", body);
    if (result === null)
      return fail(502, { values, invalid, result, unavailable: true });
    return { values, invalid, result, unavailable: false };
  },
};
