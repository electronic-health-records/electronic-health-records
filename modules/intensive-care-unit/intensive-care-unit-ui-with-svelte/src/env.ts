import { defineEnvVars } from "@sveltejs/kit/env";

export const variables = defineEnvVars({
  // Where the service is, read on the server only.
  ICU_API_URL: { schema: (input) => input || "http://127.0.0.1:1261" },
});
