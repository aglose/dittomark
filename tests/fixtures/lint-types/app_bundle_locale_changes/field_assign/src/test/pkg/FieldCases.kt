package test.pkg

import android.content.res.Configuration
import java.util.Locale

class Holder {
    fun first(config: Configuration) {
        //noinspection AppBundleLocaleChanges
        config.setLocale(Locale.FRENCH)
    }

    fun readOnly(config: Configuration): Locale? {
        return config.locale
    }

    fun second(config: Configuration) {
        config.locale = Locale.GERMAN
    }
}
