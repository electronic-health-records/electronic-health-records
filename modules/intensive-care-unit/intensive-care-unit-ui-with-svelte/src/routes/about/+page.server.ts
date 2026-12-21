import { ICU_API_URL } from "$app/env/private";
import { call, type Site } from "#lib/service.js";
import type { Tables } from "#lib/icu.js";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async () => {
  const [tables, site] = await Promise.all([
    call<Tables>(ICU_API_URL, "/api/tables"),
    call<Site>(ICU_API_URL, "/api/site"),
  ]);
  return { tables, site };
};
