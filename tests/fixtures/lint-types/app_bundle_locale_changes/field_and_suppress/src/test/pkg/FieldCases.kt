package test.pkg

import android.annotation.SuppressLint
import android.content.res.Configuration
import java.util.Locale

class Holder {
    @SuppressLint("AppBundleLocaleChanges")
    fun first(config: Configuration) {
        config.setLocale(Locale.FRENCH)
    }

    fun readOnly(config: Configuration): Locale? {
        return config.locale
    }

    fun second(config: Configuration) {
        config.locale = Locale.GERMAN
    }
}
