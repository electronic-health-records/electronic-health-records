package org.electronichealthrecord.core

/** The words of a multiple birth (MB-1; UI `births`). */
public data class Births(
    /** "Birth order". */
    val order: String,
    /** "Not recorded". */
    val unset: String,
    /** "{kind} {order} of {count}". */
    val place: String,
    /** One word for each [BirthKind], in the order of its entries. */
    val kinds: List<String>,
) {
    /** A birth in words, "Twin 2 of 2". An order that is not recorded is said, and so is a number of babies not known. */
    public fun text(birth: MultipleBirth): String {
        val kind = kinds[birth.kind.ordinal]
        val babies = birth.kind.babies
        return when {
            birth.kind == BirthKind.SINGLE -> kind
            babies == null || birth.order == null -> "$kind · $order: ${birth.order ?: unset}"
            else -> place.replace("{kind}", kind).replace("{order}", "${birth.order}").replace("{count}", "$babies")
        }
    }
}

/**
 * The app's words (spec/mobile-apps/index.md §3 item 7). Where a key has the web UI's meaning it has the web UI's name and
 * English (electronic-health-record-ui-with-svelte/src/lib/strings.ts). English is the source; the other 51 locales are in `StringsTables.kt`, chosen by `Locales`, and are machine-written and not reviewed by a speaker (WL-9).
 */
public data class Strings(
    /** The product name (UI `homeTitle`). */
    val homeTitle: String,
    /** The not-for-clinical-use notice (UI `notClinical`). */
    val notClinical: String,
    /** The prefix of a warning, read before it (app only). */
    val warningPrefix: String,
    /** A missing value (UI `notAvailable`). */
    val notAvailable: String,
    /** The banner's accessibility label (UI `bannerLabel`). */
    val bannerLabel: String,
    /** UI `bannerBorn`. */
    val bannerBorn: String,
    /** UI `bannerNoBirthDate`. */
    val bannerNoBirthDate: String,
    /** UI `bannerNationalNumber`. */
    val bannerNationalNumber: String,
    /** UI `bannerOtherId`. */
    val bannerOtherId: String,
    /** UI `bannerNone`. */
    val bannerNone: String,
    /** UI `bannerDrill`. */
    val bannerDrill: String,
    /** UI `bannerTemporaryIdentity`. */
    val bannerTemporaryIdentity: String,
    /** The heading over the sample banner on the home screen (app only). */
    val sampleHeading: String,
    /** UI `signInRequired`. */
    val signInRequired: String,
    /** UI `forbidden`. */
    val forbidden: String,
    /** UI `rateLimited`. */
    val rateLimited: String,
    /** UI `searchNothing`. */
    val searchNothing: String,
    /** UI `noResults`. */
    val noResults: String,
    /** UI `error`. */
    val error: String,
    /** UI `names.goesBy`. */
    val goesBy: String,
    /** UI `births`. */
    val births: Births,
) {
    public companion object {
        /** English, the source. */
        public val ENGLISH: Strings = Strings(
            homeTitle = "Electronic Health Record",
            notClinical = "Not for clinical use. Do not enter real patient data.",
            warningPrefix = "Important",
            notAvailable = "not available",
            bannerLabel = "Patient banner",
            bannerBorn = "Born",
            bannerNoBirthDate = "Birth date not recorded",
            bannerNationalNumber = "National health number",
            bannerOtherId = "Other identifier",
            bannerNone = "none recorded",
            bannerDrill = "DRILL — NOT A REAL PATIENT. Nothing recorded here belongs to a person.",
            bannerTemporaryIdentity =
                "TEMPORARY IDENTITY — NOT YET IDENTIFIED. The name and birth date are placeholders, not this person's own.",
            sampleHeading = "Sample patient (synthetic)",
            signInRequired = "Sign in to continue.",
            forbidden = "Your role does not allow this.",
            rateLimited = "Too many requests just now. This one was not carried out and nothing was changed. Wait a moment and try again.",
            searchNothing = "Enter at least one search term.",
            noResults = "No patient matches.",
            error = "The request failed. Do not assume that it was done, or that there is nothing to show.",
            goesBy = "Goes by",
            births = Births(
                order = "Birth order",
                unset = "Not recorded",
                place = "{kind} {order} of {count}",
                kinds = listOf(
                    "Single birth",
                    "Twin",
                    "Triplet",
                    "Quadruplet",
                    "Quintuplet",
                    "Sextuplet",
                    "Septuplet",
                    "Octuplet",
                    "Nonuplet",
                    "Multiple birth, number not known or over nine",
                ),
            ),
        )
    }
}
