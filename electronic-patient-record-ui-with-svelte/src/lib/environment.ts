// Which system this is, on every page (SAFER System Management 2.2, H-101): a test, training or developer
// deployment must not be taken for the live one, and a deployment that does not say must not pass for it.
//
// `EPR_ENVIRONMENT` names the deployment. Only `production` shows nothing. Any other name that is short
// lowercase letters, digits and hyphens is shown as "not the live system". An unset or malformed value shows
// "this system does not say", never a guess: a typo must not hide the warning, and deployer text is never
// shown unchecked.

/** What the banner says, if anything. */
export type EnvironmentNotice =
  { kind: "live" } | { kind: "not-live"; name: string } | { kind: "unknown" };

const NAME = /^[a-z0-9][a-z0-9-]{0,31}$/;

/** Read `EPR_ENVIRONMENT` as the banner should show it. */
export function environmentNotice(raw: string | undefined): EnvironmentNotice {
  const value = (raw ?? "").trim();
  if (value === "production") return { kind: "live" };
  if (NAME.test(value)) return { kind: "not-live", name: value };
  return { kind: "unknown" };
}
