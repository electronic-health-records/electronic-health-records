package org.electronichealthrecord.core

/**
 * The national health number: which identifier system it is in, and how it is written.
 *
 * The system is a deployment's setting (NV-5). Only a number of the default system is stripped, joined and grouped; any
 * other is shown and compared exactly as stored, as the service looks it up (`identifier_key`).
 */
public object NationalNumber {
    /** The identifier system URI where a deployment sets none (UI `NATIONAL_NUMBER_SYSTEM`). */
    public const val SYSTEM: String = "https://fhir.nhs.uk/Id/nhs-number"

    /** The system a deployment's [setting] names; the default for an absent or blank one. */
    public fun configured(setting: String?): String = setting?.trim()?.takeIf { it.isNotEmpty() } ?: SYSTEM

    /** What makes two values of [system] the same number, and what a search sends. */
    internal fun key(value: String, system: String): String = if (system == SYSTEM) digits(value) else value

    /** A number as written ("943 476 5919", "943-476-5919") without its spaces and hyphens (UI `nationalNumberDigits`). */
    public fun digits(text: String): String = text.filterNot { it.isWhitespace() || it == '-' }

    /**
     * Every different national health number among [identifiers], in record order (UI `nationalNumbers`). In the default
     * system they are digits, and a number written twice, with or without spaces, is one number.
     */
    public fun all(identifiers: List<Identifier>, system: String = SYSTEM): List<String> =
        identifiers.filter { it.system == system }.map { key(it.value, system) }.distinct()

    /** What a reader is shown: every different number, never only the first (CQ-47, CQ-65); `null` for none. */
    public fun text(identifiers: List<Identifier>, system: String = SYSTEM): String? =
        all(identifiers, system).takeIf { it.isNotEmpty() }?.joinToString(", ") { if (system == SYSTEM) display(it) else it }

    /** A number of the default system: ten digits as `3 3 4` groups; anything else as stored (UI `nationalNumberDisplay`). */
    public fun display(value: String): String =
        if (value.length == 10 && value.all { it in '0'..'9' }) {
            "${value.substring(0, 3)} ${value.substring(3, 6)} ${value.substring(6)}"
        } else {
            value
        }
}

/**
 * The patient banner's words for one stored patient (UI `PatientBanner.svelte`; spec/mobile-apps/index.md §3).
 *
 * Every line is whole: nothing here shortens a name or an identifier, and the screen must wrap, never truncate (hazard
 * H-061). An absent part says so in words; it is never an empty line. Not here yet: the age (it needs the site's time
 * zone), sex, photo, allergies, death and needs lines.
 */
public data class BannerText(
    /** Lines that must be read before the identity, in order: drill, then temporary identity. */
    val alerts: List<String>,
    /** `FAMILY, Given Given`, or "not available". */
    val name: String,
    /** "Goes by: Robert" (GN-1); `null` where it is the first given name and where nobody recorded it. */
    val goesBy: String?,
    /** "Twin 2 of 2" (MB-1); `null` for a person born alone and where nobody recorded it. */
    val multipleBirth: String?,
    /** `Born: …`. */
    val born: String,
    /** `National health number: …`: every different one, separated by ", " (CQ-65). */
    val nationalNumber: String,
    /** `Other identifier: …`, the first identifier of another system. */
    val otherIdentifier: String,
) {
    /** Every line in reading order, as a screen reader should hear the banner. */
    val lines: List<String> get() = alerts + listOfNotNull(name, goesBy, multipleBirth, born, nationalNumber, otherIdentifier)

    public companion object {
        /** The banner for [stored], in [strings]; [nationalSystem] is the deployment's ([NationalNumber.configured]). */
        public fun of(
            stored: StoredPatient,
            strings: Strings = Strings.ENGLISH,
            nationalSystem: String = NationalNumber.SYSTEM,
        ): BannerText {
            val p = stored.patient
            val alerts = buildList {
                if (stored.drill) add(strings.bannerDrill)
                if (p.temporaryIdentity) add(strings.bannerTemporaryIdentity)
            }
            val first = p.names.firstOrNull()
            val parts = listOfNotNull(first?.family?.uppercase(java.util.Locale.ROOT), first?.given?.joinToString(" ")).filter { it.isNotEmpty() }
            val name = if (parts.isEmpty()) strings.notAvailable else parts.joinToString(", ")
            val birth = p.birthDate?.takeIf { it.isNotEmpty() } ?: strings.bannerNoBirthDate
            val national = NationalNumber.text(p.identifiers, nationalSystem)
            val other = p.identifiers.firstOrNull { it.system != nationalSystem }
            return BannerText(
                alerts = alerts,
                name = name,
                goesBy = first?.goesBy?.takeIf { it != first.given.firstOrNull() }?.let { "${strings.goesBy}: $it" },
                multipleBirth = p.multipleBirth?.takeIf { it.kind != BirthKind.SINGLE }?.let { strings.births.text(it) },
                born = "${strings.bannerBorn}: $birth",
                nationalNumber = "${strings.bannerNationalNumber}: ${national ?: strings.bannerNone}",
                otherIdentifier = "${strings.bannerOtherId}: ${other?.let { "${it.system} ${it.value}" } ?: strings.bannerNone}",
            )
        }
    }
}
