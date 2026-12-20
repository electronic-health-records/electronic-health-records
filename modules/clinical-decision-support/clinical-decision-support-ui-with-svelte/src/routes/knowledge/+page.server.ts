import { CDS_API_URL } from "$app/env/private";
import { call, type Knowledge, type Site } from "#lib/service.js";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = async () => {
  const [knowledge, site] = await Promise.all([
    call<Knowledge[]>(CDS_API_URL, "/api/knowledge"),
    call<Site>(CDS_API_URL, "/api/site"),
  ]);
  return { knowledge, site };
};
