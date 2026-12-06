package test.pkg

import android.preference.PreferenceActivity

class GoodPrefActivity : PreferenceActivity() {
    override fun isValidFragment(fragmentName: String?): Boolean = true
}
