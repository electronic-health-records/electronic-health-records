package org.electronichealthrecord.app

import org.electronichealthrecord.core.AdministrativeSex
import org.electronichealthrecord.core.HumanName
import org.electronichealthrecord.core.Identifier
import org.electronichealthrecord.core.NationalNumber
import org.electronichealthrecord.core.Patient
import org.electronichealthrecord.core.StoredPatient

/**
 * Synthetic patients for previews and the home screen's sample. Not real people (spec/mobile-apps/index.md §3 item 8).
 * The national health number is from the 999 range that no real person is given.
 */
object SyntheticPatients {
    /** A drill patient with every banner part present and a long name, to show wrapping. */
    val SAMPLE: StoredPatient = StoredPatient(
        id = "00000000-0000-4000-8000-000000000001",
        version = 1,
        author = "synthetic",
        patient = Patient(
            names = listOf(HumanName("Featherstonehaugh-Montgomery", listOf("Alexandra", "Bartholomew"))),
            birthDate = "1980-03-14",
            sex = AdministrativeSex.FEMALE,
            identifiers = listOf(
                Identifier(NationalNumber.SYSTEM, "9990000018"),
                Identifier("urn:example:mrn", "MRN-0001"),
            ),
        ),
        drill = true,
    )
}
