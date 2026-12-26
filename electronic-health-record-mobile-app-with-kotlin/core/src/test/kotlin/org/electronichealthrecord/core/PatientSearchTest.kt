package org.electronichealthrecord.core

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNull

class PatientSearchTest {
    private val base = "https://ehr.example.org"

    @Test
    fun nothingEnteredSendsNothing() {
        assertEquals(emptyList(), PatientSearch.query("", "  ", " - "))
        assertNull(PatientSearch.request(base, "1", family = "   "))
    }

    @Test
    fun aGivenNameNarrowsASearchAndIsNoneAlone() {
        assertNull(PatientSearch.request(base, "1", given = "Robert"))
        assertEquals(
            listOf("birth_date" to "1980", "given" to "Robert"),
            PatientSearch.query("", "1980", "", " Robert "),
        )
        assertEquals(
            "$base/api/patients?family=Smith&given=Robert",
            PatientSearch.request(base, "1", family = "Smith", given = "Robert")!!.url,
        )
    }

    @Test
    fun allThreeInTheWebUisOrder() {
        val q = PatientSearch.query(" Smith ", " 1980-02-03 ", "943 476-5919")
        assertEquals(
            listOf(
                "family" to "Smith",
                "birth_date" to "1980-02-03",
                "identifier" to "https://fhir.nhs.uk/Id/nhs-number|9434765919",
            ),
            q,
        )
    }

    @Test
    fun aSecondCountrysNumberIsSentAsTypedUnderItsOwnSystem() {
        val q = PatientSearch.query("", "", " 19121212-1212 ", nationalSystem = "urn:oid:1.2.3")
        assertEquals(listOf("identifier" to "urn:oid:1.2.3|19121212-1212"), q)
    }

    @Test
    fun theRequestIsAnApiGetWithTheVersionHeaderAndEncodedValues() {
        val r = PatientSearch.request(base, "1", family = "O'Brien", nationalNumber = "9434765919")!!
        assertEquals("GET", r.method)
        assertEquals("1", r.headers[ApiRequest.VERSION_HEADER])
        assertEquals(
            "$base/api/patients?family=O%27Brien&identifier=https%3A%2F%2Ffhir.nhs.uk%2FId%2Fnhs-number%7C9434765919",
            r.url,
        )
    }

    @Test
    fun aBadBaseOrVersionIsStillRefused() {
        assertFailsWith<ApiRequestException> { PatientSearch.request("http://ehr.example.org", "1", family = "A") }
        assertFailsWith<ApiRequestException> { PatientSearch.request(base, "v 1", family = "A") }
    }

    @Test
    fun theNextLinkIsFollowedAsTheSameSearchWithItsCursor() {
        val link = "</api/patients?family=O%27Brien&limit=2&cursor=ab%2Bc%3D%3D>; rel=\"next\""
        val r = PatientSearch.nextRequest(base, "1", link)!!
        assertEquals("$base/api/patients?family=O%27Brien&limit=2&cursor=ab%2Bc%3D%3D", r.url)
        assertEquals("1", r.headers[ApiRequest.VERSION_HEADER])
    }

    @Test
    fun noNextLinkOrAnotherTargetIsNotFollowed() {
        assertNull(PatientSearch.nextRequest(base, "1", null))
        assertNull(PatientSearch.nextRequest(base, "1", "</api/patients?family=A>; rel=\"prev\""))
        assertNull(PatientSearch.nextRequest(base, "1", "<https://evil.example/api/patients?cursor=x>; rel=\"next\""))
        assertNull(PatientSearch.nextRequest(base, "1", "</api/other?cursor=x>; rel=\"next\""))
        assertNull(PatientSearch.nextRequest(base, "1", "</api/patients>; rel=\"next\""))
        assertNull(PatientSearch.nextRequest(base, "1", "/api/patients?cursor=x; rel=\"next\""))
        assertNull(PatientSearch.nextRequest(base, "1", "</api/patients?>; rel=\"next\""))
    }

    @Test
    fun theNextLinkIsFoundAfterAnother() {
        val r = PatientSearch.nextRequest(base, "1", "</api/patients?a=1>; rel=\"prev\", </api/patients?a=2>; rel=\"next\"")
        assertEquals("$base/api/patients?a=2", r?.url)
    }

    @Test
    fun aPlusInAValueIsSentEncoded() {
        assertEquals("$base/api/patients?family=a%2Bb", PatientSearch.request(base, "1", family = "a+b")!!.url)
    }
}
