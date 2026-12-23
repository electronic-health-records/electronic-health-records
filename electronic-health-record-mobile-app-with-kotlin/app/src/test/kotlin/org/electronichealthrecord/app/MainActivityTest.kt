// The app's one activity as Android starts it: what it shows, and what it keeps out of a screenshot.
package org.electronichealthrecord.app

import android.view.WindowManager
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.electronichealthrecord.core.Strings
import org.junit.Assert.assertNotEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [36])
class MainActivityTest {
    @get:Rule val rule = createAndroidComposeRule<MainActivity>()

    @Test fun itOpensOnTheHomeScreen() {
        rule.onNodeWithText(Strings.ENGLISH.homeTitle).assertIsDisplayed()
    }

    /** No screenshot, no recording, and no picture of a patient in the list of recent apps (H-061). */
    @Test fun itsWindowIsSecure() {
        assertNotEquals(0, rule.activity.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE)
    }
}
