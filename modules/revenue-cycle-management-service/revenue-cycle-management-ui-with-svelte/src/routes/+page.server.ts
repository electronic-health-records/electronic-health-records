import { fail } from "@sveltejs/kit";
import { claimBody, values, type FindingKind, type Money } from "#lib/forms.ts";
import { post } from "#lib/server/api.ts";
import { today } from "#lib/server/today.ts";
import type { Actions, PageServerLoad } from "./$types.js";

type Answered = {
  status: string;
  clean: boolean;
  total: Money;
  report: { findings: { line_id: string | null; kind: FindingKind }[] };
};

/** Today, where the server is: a first value for a date, which the reader can change. */
export const load: PageServerLoad = () => ({
  today: today(),
});

export const actions: Actions = {
  default: async ({ request }) => {
    const form = values(await request.formData());
    const read = claimBody(form);
    if (!read.ok) return fail(400, { form, errors: read.errors });
    const answer = await post<Answered>("/api/claims/check", read.body);
    if (!answer.ok) return fail(422, { form, refusal: answer.message });
    return { form, claim: answer.data };
  },
};
