package fixtures.sld.negative

// Negative thresholds: every string that is not in an annotation counts, once is enough,
// and only the empty one is left out (by the default pattern `$^`).
@Suppress("in an annotation")
val a = ""
val b = """"""
val c = $$""
val d = "x"
val e = "${""}"
val f = "$a"
val g = '"'
