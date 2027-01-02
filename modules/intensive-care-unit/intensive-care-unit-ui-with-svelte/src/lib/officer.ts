import type { Site } from "./service.js";
import { STRINGS } from "./strings.js";

/** Who accepts the risks at this site: a name, that there is none, or that it could not be read. */
export function officer(site: Site | null): string {
  if (site === null) return STRINGS.officerUnread;
  return site.clinical_safety_officer ?? STRINGS.noOfficer;
}
