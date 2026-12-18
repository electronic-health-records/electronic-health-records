package org.electronicpatientrecord.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue

/** The paths the iOS app also runs (AC-10): both refuse the same ones, with the same error. */
class ApiPathsFixtureTest {
    @Serializable
    private data class Paths(val accepted: List<String>, val refused: List<String>)

    private val base = "https://epr.example.org"
    private val json = Json { ignoreUnknownKeys = true }

    private fun load(): Paths {
        // Gradle runs a module's tests in the module's directory; walk up to the repository root.
        var dir: File? = File("").absoluteFile
        while (dir != null) {
            val file = File(dir, "spec/mobile-apps/fixtures/api-paths.json")
            if (file.isFile) return json.decodeFromString(Paths.serializer(), file.readText())
            dir = dir.parentFile
        }
        error("spec/mobile-apps/fixtures/api-paths.json was not found above ${File("").absolutePath}")
    }

    @Test fun everyAcceptedPathIsSentAsWritten() {
        val paths = load().accepted
        assertTrue(paths.size >= 5)
        for (path in paths) assertEquals(base + path, ApiRequest.get(base, path, apiVersion = "1").url)
    }

    @Test fun everyRefusedPathIsATypedError() {
        val paths = load().refused
        assertTrue(paths.size >= 20)
        for (path in paths) {
            val e = assertFailsWith<ApiRequestException>(path) { ApiRequest.get(base, path, apiVersion = "1") }
            assertEquals(ApiRequestError.BAD_PATH_SEGMENT, e.error, path)
        }
    }
}
