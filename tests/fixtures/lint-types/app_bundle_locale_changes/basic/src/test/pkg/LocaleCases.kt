package test.pkg

import android.content.res.Configuration
import android.os.LocaleList
import java.util.Locale

class Unrelated {
    var locale: Locale? = null
    fun setLocale(l: Locale) {}
    fun setLocales(l: LocaleList) {}
}

fun changeLocale(config: Configuration, other: Unrelated, locales: LocaleList) {
    other.setLocale(Locale.US)
    other.setLocales(locales)
    other.locale = Locale.US
    config.setLocale(Locale.FRENCH)
    config.setLocales(locales)
}
