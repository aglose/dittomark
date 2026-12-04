package test.pkg

import androidx.compose.ui.text.intl.Locale
import androidx.compose.ui.text.intl.LocaleList

val ok = Locale("en-US")
val bad = Locale("en_US")
val named = Locale(languageTag = "en_GB")
val list = LocaleList("en_US,fr_FR")
val listNamed = LocaleList(languageTags = "de_DE")
val listOk = LocaleList("en-US")
val parens = Locale(("pt_BR"))
val concat = Locale("en" + "_US")
val template = Locale("en_${"US"}")
val raw = Locale("""en_US""")
val escaped = Locale("en_US")
val nested = LocaleList(Locale("es_ES"), Locale("es-MX"))
const val TAG = "it_IT"
val constant = Locale(TAG)
val platform = java.util.Locale("en_US")
val qualified = androidx.compose.ui.text.intl.Locale("ja_JP")
