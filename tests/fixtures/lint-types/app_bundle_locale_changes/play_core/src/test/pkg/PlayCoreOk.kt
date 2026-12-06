package test.pkg

import android.content.res.Configuration
import com.google.android.play.core.splitinstall.SplitInstallRequest
import java.util.Locale

fun okWithPlayCore(config: Configuration) {
    SplitInstallRequest.Builder().addLanguage(Locale.FRENCH)
    config.setLocale(Locale.FRENCH)
}
