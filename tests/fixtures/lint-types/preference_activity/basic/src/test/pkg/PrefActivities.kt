package test.pkg

import android.preference.PreferenceActivity

class BadPrefActivity : PreferenceActivity()

class GoodPrefActivity : PreferenceActivity() {
    override fun isValidFragment(fragmentName: String?): Boolean = true
}

class PrivatePrefActivity : PreferenceActivity()

class ImplicitPrefActivity : PreferenceActivity()
