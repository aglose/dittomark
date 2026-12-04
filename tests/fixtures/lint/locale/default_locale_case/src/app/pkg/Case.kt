package app.pkg

import java.util.Locale

fun f(x: Int) {
    "abc".toUpperCase()
    "abc".toLowerCase()
    "abc".capitalize()
    "abc".decapitalize()
    'c'.toUpperCase()
    'c'.toLowerCase()
    "abc".toUpperCase(Locale.ROOT)
    "abc".toLowerCase(Locale.ROOT)
    "abc".capitalize(Locale.ROOT)
    "abc".decapitalize(Locale.ROOT)
    "abc".toUpperCase(locale = Locale.ROOT)
    ("abc").toUpperCase()
    "a$x".toUpperCase()
    "abc"?.toUpperCase()
    """abc""".capitalize()
    "abc".uppercase()
    "abc".lowercase()
    "abc".toUpperCase().also { throw IllegalStateException(it) }
}
