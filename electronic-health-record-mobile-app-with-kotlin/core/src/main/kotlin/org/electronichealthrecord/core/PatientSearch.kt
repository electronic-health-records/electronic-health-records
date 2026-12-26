package org.electronichealthrecord.core

/**
 * The patient search request (MP-7), the same searches as the web UI's `searchQuery`
 * (electronic-health-record-ui-with-svelte/src/lib/patient.ts): `family`, `birth_date` and `identifier`, narrowed by
 * `given`, which alone is no search (GN-3).
 *
 * Text is trimmed; a national health number is sent under the deployment's system ([NationalNumber.configured]): in the
 * default one as its digits, with spaces and hyphens removed, and in any other as typed. A search with nothing entered
 * is not sent: the service refuses it (400).
 */
public object PatientSearch {
    /** The path of the search. */
    public const val PATH: String = "/api/patients"

    /** The digits of a national health number written as "943 476 5919" or "943-476-5919". */
    public fun nationalNumberDigits(text: String): String = NationalNumber.digits(text)

    /** The query items for what was entered, in the web UI's order; empty when nothing was entered that a search may be made by. */
    public fun query(
        family: String,
        birthDate: String,
        nationalNumber: String,
        given: String = "",
        nationalSystem: String = NationalNumber.SYSTEM,
    ): List<Pair<String, String>> {
        val items = mutableListOf<Pair<String, String>>()
        if (family.isNotBlank()) items += "family" to family.trim()
        if (birthDate.isNotBlank()) items += "birth_date" to birthDate.trim()
        val number = NationalNumber.key(nationalNumber.trim(), nationalSystem)
        if (number.isNotEmpty()) items += "identifier" to "$nationalSystem|$number"
        if (given.isNotBlank() && items.isNotEmpty()) items += "given" to given.trim()
        return items
    }

    /**
     * The `GET /api/patients` request for what was entered, or `null` when nothing was entered.
     *
     * @throws ApiRequestException when [base] or [apiVersion] breaks an [ApiRequest] rule.
     */
    public fun request(
        base: String,
        apiVersion: String,
        family: String = "",
        birthDate: String = "",
        nationalNumber: String = "",
        given: String = "",
        nationalSystem: String = NationalNumber.SYSTEM,
        allowLoopbackHttp: Boolean = false,
    ): ApiRequest? {
        val items = query(family, birthDate, nationalNumber, given, nationalSystem)
        if (items.isEmpty()) return null
        return ApiRequest.get(base, PATH, items, apiVersion, allowLoopbackHttp)
    }

    /**
     * The request for the next page named by a `Link` header, or `null` when the header names none.
     *
     * Only a relative `rel="next"` target on [PATH] is followed (the service sends `</api/patients?...&cursor=...>`); any
     * other target, an absolute URL included, is ignored, so a header can never send the app to another host or path.
     *
     * @throws ApiRequestException when [base] or [apiVersion] breaks an [ApiRequest] rule.
     */
    public fun nextRequest(
        base: String,
        apiVersion: String,
        linkHeader: String?,
        allowLoopbackHttp: Boolean = false,
    ): ApiRequest? {
        val target = nextTarget(linkHeader) ?: return null
        if (!target.startsWith("$PATH?")) return null
        val items = target.substringAfter('?').split('&').filter { it.isNotEmpty() }.map { part ->
            val name = part.substringBefore('=')
            val value = part.substringAfter('=', "")
            decode(name) to decode(value)
        }
        if (items.isEmpty()) return null
        return ApiRequest.get(base, PATH, items, apiVersion, allowLoopbackHttp)
    }

    private fun nextTarget(header: String?): String? {
        for (link in header.orEmpty().split(',')) {
            val parts = link.split(';').map { it.trim() }
            val target = parts.firstOrNull() ?: continue
            if (!target.startsWith("<") || !target.endsWith(">")) continue
            if (parts.drop(1).any { it.replace(" ", "").lowercase() == "rel=\"next\"" }) {
                return target.substring(1, target.length - 1)
            }
        }
        return null
    }

    private fun decode(text: String): String =
        try {
            java.net.URLDecoder.decode(text.replace("+", "%2B"), "UTF-8")
        } catch (_: IllegalArgumentException) {
            text
        }
}
