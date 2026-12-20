import { fail } from "@sveltejs/kit";
import { measuresBody, values } from "#lib/forms.ts";
import { post } from "#lib/server/api.ts";
import type { Actions } from "./$types.js";

type Answered = {
  clean_claim_rate: number | null;
  days_in_receivables: number | null;
};

export const actions: Actions = {
  default: async ({ request }) => {
    const form = values(await request.formData());
    const read = measuresBody(form);
    if (!read.ok) return fail(400, { form, errors: read.errors });
    const answer = await post<Answered>("/api/measures", read.body);
    if (!answer.ok) return fail(422, { form, refusal: answer.message });
    return { form, measures: answer.data };
  },
};
