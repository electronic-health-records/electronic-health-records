import { defineEnvVars } from "@sveltejs/kit/env";

export const variables = defineEnvVars({
  // Base URL of the service, read on the server only.
  RCM_API_URL: { schema: (input) => input || "http://127.0.0.1:1242" },
});
