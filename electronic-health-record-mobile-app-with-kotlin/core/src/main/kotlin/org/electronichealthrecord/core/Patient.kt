package org.electronichealthrecord.core

import kotlinx.serialization.KSerializer
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.descriptors.PrimitiveKind
import kotlinx.serialization.descriptors.PrimitiveSerialDescriptor
import kotlinx.serialization.descriptors.SerialDescriptor
import kotlinx.serialization.encoding.Decoder
import kotlinx.serialization.encoding.Encoder
import kotlinx.serialization.json.Json

// The service's patient identity shapes, as `GET /api/patients` answers them. The field names are the matcher's `Patient`
// (electronic-health-record-matcher-with-rust/src/patient.rs) and the service's `Stored` (src/patients_store.rs). Every
// list may be omitted or null and reads as empty; every single value may be omitted or null and reads as absent (`null`),
// never as an empty string or zero.

/** A person's name. */
@Serializable
public data class HumanName(
    /** The family name, if known. */
    val family: String? = null,
    /** The first given name, then any middle names. */
    val given: List<String> = emptyList(),
    /** Which of [given] the person goes by (GN-1); `null` when it is not recorded. */
    @SerialName("goes_by")
    val goesBy: String? = null,
)

/** An identifier such as a national health number. */
@Serializable
public data class Identifier(
    /** The identifier's system URI. */
    val system: String,
    /** The value within that system. */
    val value: String,
)

/** The administrative sex. Absent (`null`) is not the same as [UNKNOWN]. */
@Serializable(with = AdministrativeSexSerializer::class)
public enum class AdministrativeSex(
    /** The service's word. */
    public val wire: String,
) {
    /** Male. */
    MALE("male"),

    /** Female. */
    FEMALE("female"),

    /** Another administrative sex. */
    OTHER("other"),

    /** Not known, or no usable answer was given. */
    UNKNOWN("unknown"),
}

/** Reads the service's word strictly: an unknown value is an error, never coerced to absent or to [AdministrativeSex.UNKNOWN]. */
internal object AdministrativeSexSerializer : KSerializer<AdministrativeSex> {
    override val descriptor: SerialDescriptor = PrimitiveSerialDescriptor("AdministrativeSex", PrimitiveKind.STRING)

    override fun deserialize(decoder: Decoder): AdministrativeSex {
        val word = decoder.decodeString()
        return AdministrativeSex.entries.firstOrNull { it.wire == word }
            ?: throw SerializationException("unknown administrative sex")
    }

    override fun serialize(encoder: Encoder, value: AdministrativeSex) {
        encoder.encodeString(value.wire)
    }
}

/** How many babies there were, those who died included (MB-1). */
@Serializable(with = BirthKindSerializer::class)
public enum class BirthKind(
    /** The number of babies; `null` where it is not known or is over nine. */
    public val babies: Int?,
) {
    /** UI `births.kinds.single`. */
    SINGLE(1),

    /** UI `births.kinds.twin`. */
    TWIN(2),

    /** UI `births.kinds.triplet`. */
    TRIPLET(3),

    /** UI `births.kinds.quadruplet`. */
    QUADRUPLET(4),

    /** UI `births.kinds.quintuplet`. */
    QUINTUPLET(5),

    /** UI `births.kinds.sextuplet`. */
    SEXTUPLET(6),

    /** UI `births.kinds.septuplet`. */
    SEPTUPLET(7),

    /** UI `births.kinds.octuplet`. */
    OCTUPLET(8),

    /** UI `births.kinds.nonuplet`. */
    NONUPLET(9),

    /** UI `births.kinds.multiple`. */
    MULTIPLE(null),
    ;

    /** The service's word. */
    public val wire: String get() = name.lowercase(java.util.Locale.ROOT)
}

/** Reads the service's word strictly: an unknown value is an error, never coerced to absent or to [BirthKind.SINGLE]. */
internal object BirthKindSerializer : KSerializer<BirthKind> {
    override val descriptor: SerialDescriptor = PrimitiveSerialDescriptor("BirthKind", PrimitiveKind.STRING)

    override fun deserialize(decoder: Decoder): BirthKind {
        val word = decoder.decodeString()
        return BirthKind.entries.firstOrNull { it.wire == word } ?: throw SerializationException("unknown kind of birth")
    }

    override fun serialize(encoder: Encoder, value: BirthKind) {
        encoder.encodeString(value.wire)
    }
}

/** Whether a person was born alone or is one of several. An absent one is not recorded, never born alone. */
@Serializable
public data class MultipleBirth(
    /** How many there were. */
    val kind: BirthKind,
    /** Which baby this was, from 1; `null` when it is not recorded. */
    val order: Int? = null,
)

/** A patient identity record. */
@Serializable
public data class Patient(
    /** The record's id once stored. */
    val id: String? = null,
    /** The person's names; the first is the one shown. */
    val names: List<HumanName> = emptyList(),
    /** The birth date as stored: `YYYY`, `YYYY-MM` or `YYYY-MM-DD`. */
    @SerialName("birth_date") val birthDate: String? = null,
    /** The administrative sex, if recorded. */
    val sex: AdministrativeSex? = null,
    /** Identifiers. */
    val identifiers: List<Identifier> = emptyList(),
    /** The names and birth date are placeholders for someone not yet identified. */
    @SerialName("temporary_identity") val temporaryIdentity: Boolean = false,
    /** The multiple birth, if recorded. */
    @SerialName("multiple_birth") val multipleBirth: MultipleBirth? = null,
)

/** One stored version of a patient. */
@Serializable
public data class StoredPatient(
    /** The server's id. */
    val id: String,
    /** 1 for the first version. */
    val version: Int,
    /** Who wrote this version. */
    val author: String,
    /** The identity record. */
    val patient: Patient,
    /** A drill or test record, not a real person. */
    val drill: Boolean = false,
)

/** The answer to `GET /api/patients`. */
@Serializable
public data class PatientSearchResults(
    /** The matches, up to [limit]. */
    val results: List<StoredPatient>,
    /** The most results the service returns. */
    val limit: Int,
    /** The search names somebody who may not be shown; the service leaves this out otherwise. */
    @SerialName("not_viewable") val notViewable: Boolean = false,
) {
    public companion object {
        // coerceInputValues turns a null list into its empty default; the sex serializer is a string, so it is not coerced.
        private val json = Json {
            ignoreUnknownKeys = true
            coerceInputValues = true
        }

        /** Reads the service's JSON. @throws SerializationException when it does not fit. */
        public fun decode(text: String): PatientSearchResults = json.decodeFromString(serializer(), text)
    }
}
