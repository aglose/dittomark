package adversarial

class Regex {
    // Both agree.
    val abc = 1
    val a1 = 1
    val Abc = 1
    val Na = 1
    private val ABC = 1
    private val a1 = 1

    // \p{Lower}, \p{Alnum} (and \p{Upper}, \p{Alpha}) are ASCII-only in Java: detekt reports these.
    val é = 1
    val aé = 1

    // \p{L} is the general category L: a letter number (Nl) is not in it. detekt reports.
    val `Lⅷ` = 1

    // \p{Ll} is the general category Ll: ª is Lo, though it has the Lowercase property. detekt reports.
    val `Sª` = 1

    // \p{Nd} is every decimal digit, not only 0-9: detekt does not report these.
    val `N٣` = 1
    val `N３` = 1

    // \b and \B take the same ASCII word characters as \w (Java 19+): é is not one, so there is a
    // boundary between w and é. detekt reports.
    val wé = 1

    // (?i) without (?u) folds ASCII only: İ and the Kelvin sign are not letters of [a-z]. detekt reports.
    private val İ = 1
    private val `aK` = 1
}
